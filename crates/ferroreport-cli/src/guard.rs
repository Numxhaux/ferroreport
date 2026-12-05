//! What a request may not choose when a template runs on the server's database
//! (`serve --db`): the parameters, and the rows, whose values end up in the text of a query
//! (`$P!{}`) or choose which template a subreport loads.
//!
//! Found by following the template, the subdatasets of its tables, lists, charts and
//! crosstabs, and its subreports (read from the folders the render reads them from), and where
//! each of their parameters gets its value: passed by name, in a parameters map, from a
//! default value, from a variable or from a field. Where a step cannot be followed (a
//! subreport whose location is not known before the render), everything handed to it counts.

use ferroreport::expr::parser::BinOp;
use ferroreport::expr::Expr;
use ferroreport::model::{Band, Dataset, DatasetRun, Element, ElementKind, Parameter, Query, Report, TableColumn, Variable};
use ferroreport::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

/// The inputs of a report that must not come from a request.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Guarded {
    /// Parameters, by name.
    pub params: BTreeSet<String>,
    /// The report's rows (what its fields read).
    pub rows: bool,
}

/// Subreports followed this deep at most, as many as the renderer fills; deeper ones count as
/// not known.
const MAX_DEPTH: usize = 8;

/// The parameters a query pastes in as text: `$P!{NAME}`.
pub fn pasted(sql: &str) -> Vec<String> {
    sql.match_indices("$P!{").filter_map(|(i, _)| sql[i + 4..].split_once('}').map(|(name, _)| name.trim().to_string())).collect()
}

/// What of `report`'s inputs reaches the text of a query or the choice of a subreport, with
/// subreports read from `dirs`.
pub fn guarded(report: &Report, dirs: &[PathBuf]) -> Guarded {
    let mut store = ferroreport::image::ImageStore::new();
    for dir in dirs {
        store.add_root(dir);
    }
    // A request cannot set what chooses a subreport, so the defaults choose it.
    let constants = defaults(&report.parameters, BTreeMap::new(), &BTreeSet::new());
    Walk { store, memo: HashMap::new() }.report(report, true, &constants, 0)
}

/// What a scope (a report or a subdataset) reads, while it is followed.
#[derive(Default)]
struct Refs {
    params: BTreeSet<String>,
    vars: BTreeSet<String>,
    rows: bool,
}

impl Refs {
    /// Adds what `e` reads.
    fn add(&mut self, e: &Expr) {
        match e {
            Expr::Param(name) => {
                self.params.insert(name.to_string());
            }
            Expr::Var(name) => {
                self.vars.insert(name.to_string());
            }
            Expr::Field(_) => self.rows = true,
            Expr::Lit(_) | Expr::StaticField { .. } | Expr::Local(_) => {}
            Expr::Unary(_, e) | Expr::Cast(_, e) | Expr::As(_, e) => self.add(e),
            Expr::Closure { body, .. } => self.add(body),
            Expr::List(items) | Expr::GString(items) => items.iter().for_each(|e| self.add(e)),
            Expr::Map(entries) => entries.iter().for_each(|(k, v)| {
                self.add(k);
                self.add(v);
            }),
            Expr::Binary(_, a, b)
            | Expr::And(a, b)
            | Expr::Or(a, b)
            | Expr::Elvis(a, b)
            | Expr::Range(a, b, _)
            | Expr::Index(a, b) => {
                self.add(a);
                self.add(b);
            }
            Expr::Cond(a, b, c) => {
                self.add(a);
                self.add(b);
                self.add(c);
            }
            Expr::Method { target, args, .. } => {
                self.add(target);
                args.iter().for_each(|a| self.add(a));
            }
            Expr::Static { class, name, args } => {
                // `$R{key}` (`str("key")`) reads the resource bundle, which a request can send
                // as a parameter.
                if class.is_empty() && &**name == "str" {
                    self.params.insert(ferroreport::expr::eval::RESOURCE_BUNDLE.to_string());
                }
                args.iter().for_each(|a| self.add(a));
            }
            Expr::New { args, .. } => args.iter().for_each(|a| self.add(a)),
        }
    }
}

/// Where a subreport or a dataset run goes.
enum Target<'a> {
    /// A subreport, at the location its expression gives.
    Subreport(Option<&'a Expr>),
    /// A subdataset (`None`: one without fields), and the elements filled over its rows.
    Dataset(Option<&'a Dataset>, Vec<&'a Element>),
}

/// A subreport or a dataset run, and what is handed to it.
struct Call<'a> {
    target: Target<'a>,
    params: &'a [(String, Expr)],
    map: Option<&'a Expr>,
    data_source: Option<&'a Expr>,
    /// Its rows come from its own query on the database (without a data source).
    connection: bool,
    /// The parameters of the crosstabs it is in: their names can stand for these values.
    around: Vec<&'a Expr>,
    /// The variables of the report it sets (a subreport's return values).
    returns: Vec<&'a str>,
}

impl<'a> Call<'a> {
    fn run(run: &'a DatasetRun, elements: Vec<&'a Element>, around: &[&'a Expr]) -> Call<'a> {
        Call {
            target: Target::Dataset(run.dataset.as_ref(), elements),
            params: &run.parameters,
            map: run.parameters_map.as_ref(),
            data_source: run.data_source.as_ref(),
            connection: run.connection,
            around: around.to_vec(),
            returns: Vec::new(),
        }
    }

    /// Every expression evaluated to hand it over.
    fn exprs(&self) -> Vec<&'a Expr> {
        let mut out: Vec<&Expr> = self.params.iter().map(|(_, e)| e).collect();
        out.extend(self.map.into_iter().chain(self.data_source).chain(self.around.iter().copied()));
        if let Target::Subreport(Some(e)) = self.target {
            out.push(e);
        }
        out
    }

    /// Whether it runs its query on the database.
    fn queries(&self) -> bool {
        self.connection && self.data_source.is_none()
    }
}

/// The subreports and dataset runs in an element.
fn calls<'a>(el: &'a Element, around: &[&'a Expr], out: &mut Vec<Call<'a>>) {
    kind_calls(&el.kind, around, out);
    if let Some(c) = &el.conditional {
        for v in &c.variants {
            kind_calls(&v.kind, around, out);
        }
    }
}

fn kind_calls<'a>(kind: &'a ElementKind, around: &[&'a Expr], out: &mut Vec<Call<'a>>) {
    match kind {
        ElementKind::Frame { children, .. } => children.iter().for_each(|c| calls(c, around, out)),
        ElementKind::Subreport(sr) => out.push(Call {
            target: Target::Subreport(sr.expr.as_ref()),
            params: &sr.parameters,
            map: sr.parameters_map.as_ref(),
            data_source: sr.data_source.as_ref(),
            connection: sr.connection,
            around: around.to_vec(),
            returns: sr.returns.iter().map(|r| r.to.as_str()).collect(),
        }),
        ElementKind::Table(t) => {
            fn cells<'a>(c: &'a TableColumn, out: &mut Vec<&'a Element>) {
                let groups = c.group_headers.iter().chain(&c.group_footers).map(|(_, cell)| cell);
                let own = [&c.table_header, &c.table_footer, &c.column_header, &c.column_footer, &c.detail].into_iter().flatten();
                out.extend(own.chain(groups).map(|cell| &cell.element));
                c.children.iter().for_each(|child| cells(child, out));
            }
            let mut elements = Vec::new();
            t.columns.iter().for_each(|c| cells(c, &mut elements));
            elements.extend(t.no_data.iter().map(|cell| &cell.element));
            out.push(Call::run(&t.run, elements, around));
        }
        ElementKind::List(l) => out.push(Call::run(&l.run, l.contents.elements.iter().collect(), around)),
        ElementKind::Crosstab(c) => {
            if let Some(run) = &c.run {
                out.push(Call::run(run, Vec::new(), around));
            }
            let mut inner = around.to_vec();
            // Names starting with NUL keep the crosstab dataset's settings, not parameters.
            inner.extend(c.parameters.iter().filter(|(name, _)| !name.starts_with('\0')).map(|(_, e)| e));
            let headers = c.row_groups.iter().chain(&c.column_groups).flat_map(|g| [&g.header, &g.total_header]).flatten();
            let contents = c.cells.iter().filter_map(|cell| cell.contents.as_ref());
            for el in headers.chain(contents).chain(&c.header_cell).chain(&c.no_data_cell) {
                calls(el, &inner, out);
            }
        }
        ElementKind::Chart(chart) => {
            if let Some(run) = &chart.dataset.run {
                out.push(Call::run(run, Vec::new(), around));
            }
        }
        ElementKind::Text(_)
        | ElementKind::Line { .. }
        | ElementKind::Rectangle { .. }
        | ElementKind::Ellipse { .. }
        | ElementKind::Image(_)
        | ElementKind::CrosstabRest(_)
        | ElementKind::Barcode(_)
        | ElementKind::Content { .. }
        | ElementKind::Break
        | ElementKind::ColumnBreak
        | ElementKind::Unsupported(_) => {}
    }
}

fn bands(r: &Report) -> impl Iterator<Item = &Band> {
    let single = [
        &r.background,
        &r.title,
        &r.page_header,
        &r.column_header,
        &r.column_footer,
        &r.page_footer,
        &r.last_page_footer,
        &r.summary,
        &r.no_data,
    ];
    let groups = r.groups.iter().flat_map(|g| g.header.iter().chain(&g.footer));
    single.into_iter().flatten().chain(&r.detail).chain(groups)
}

/// The text an expression gives before any row is read, when it is made only of strings and
/// parameters whose values are known (`$P{SUBREPORT_DIR} + "lines.jasper"`).
fn constant(e: &Expr, known: &BTreeMap<String, String>) -> Option<String> {
    match e {
        Expr::Lit(Value::Str(s)) => Some(s.to_string()),
        Expr::Param(name) => known.get(&**name).cloned(),
        Expr::Binary(BinOp::Add, a, b) => Some(constant(a, known)? + &constant(b, known)?),
        Expr::GString(parts) => parts.iter().map(|p| constant(p, known)).collect(),
        _ => None,
    }
}

/// The parameters whose values are known: those in `known`, then the defaults of the others,
/// in order, except those in `unknown`.
fn defaults(
    parameters: &[Parameter],
    mut known: BTreeMap<String, String>,
    unknown: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    for p in parameters {
        if known.contains_key(&p.name) || unknown.contains(&p.name) {
            continue;
        }
        if let Some(v) = p.default.as_ref().and_then(|d| constant(d, &known)) {
            known.insert(p.name.clone(), v);
        }
    }
    known
}

/// A report or a subdataset, as followed.
struct Scope<'a> {
    parameters: &'a [Parameter],
    variables: &'a [Variable],
    /// Its query, when it runs on the database.
    query: Option<&'a Query>,
    elements: Vec<&'a Element>,
}

struct Walk {
    /// Subreports are read from here, as the render reads them.
    store: ferroreport::image::ImageStore,
    /// What each subreport needs, by location and the values that choose its own subreports.
    memo: HashMap<String, Guarded>,
}

impl Walk {
    fn report(&mut self, r: &Report, queries: bool, known: &BTreeMap<String, String>, depth: usize) -> Guarded {
        let scope = Scope {
            parameters: &r.parameters,
            variables: &r.variables,
            query: r.query.as_ref().filter(|_| queries),
            elements: bands(r).flat_map(|b| &b.elements).collect(),
        };
        self.scope(&scope, known, depth)
    }

    fn scope(&mut self, scope: &Scope, known: &BTreeMap<String, String>, depth: usize) -> Guarded {
        let mut found = Vec::new();
        for el in &scope.elements {
            calls(el, &[], &mut found);
        }
        let mut need = Refs::default();
        if let Some(q) = scope.query {
            need.params.extend(pasted(&q.text));
        }
        for call in &found {
            // Which template runs on the database is the template's to choose.
            if let Target::Subreport(Some(e)) = call.target {
                need.add(e);
            }
            let inner = match &call.target {
                Target::Subreport(location) => self.subreport(call, *location, known, depth),
                Target::Dataset(dataset, elements) => {
                    let empty = Dataset::default();
                    let dataset = dataset.unwrap_or(&empty);
                    let inner = Scope {
                        parameters: &dataset.parameters,
                        variables: &dataset.variables,
                        query: dataset.query.as_ref().filter(|_| call.queries()),
                        elements: elements.clone(),
                    };
                    let known = passed(call, &dataset.parameters, known);
                    Some(self.scope(&inner, &known, depth))
                }
            };
            let Some(inner) = inner else {
                // Not known: whatever it is handed may reach its queries.
                call.exprs().into_iter().for_each(|e| need.add(e));
                continue;
            };
            if !inner.params.is_empty() {
                for name in &inner.params {
                    match call.params.iter().find(|(n, _)| n == name) {
                        Some((_, e)) => need.add(e),
                        // Its default, or the value it takes from this report by name
                        // (REPORT_LOCALE, hyphenation).
                        None => {
                            need.params.insert(name.clone());
                        }
                    }
                }
                // A map can hand over any parameter.
                call.map.into_iter().chain(call.around.iter().copied()).for_each(|e| need.add(e));
            }
            if inner.rows {
                if let Some(e) = call.data_source {
                    need.add(e);
                }
            }
        }
        // Then what the defaults and variables read, until nothing is added.
        let (mut seen_params, mut seen_vars) = (BTreeSet::new(), BTreeSet::new());
        loop {
            let mut more = Refs::default();
            for name in need.params.difference(&seen_params) {
                if let Some(e) = scope.parameters.iter().find(|p| &p.name == name).and_then(|p| p.default.as_ref()) {
                    more.add(e);
                }
            }
            for name in need.vars.difference(&seen_vars) {
                for v in scope.variables.iter().filter(|v| &v.name == name) {
                    v.expression.iter().chain(&v.initial).for_each(|e| more.add(e));
                }
                // A subreport's return value: what it is handed.
                for call in found.iter().filter(|c| c.returns.contains(&name.as_str())) {
                    call.exprs().into_iter().for_each(|e| more.add(e));
                }
            }
            seen_params.clone_from(&need.params);
            seen_vars.clone_from(&need.vars);
            need.params.extend(more.params);
            need.vars.extend(more.vars);
            need.rows |= more.rows;
            if need.params.len() == seen_params.len() && need.vars.len() == seen_vars.len() {
                break;
            }
        }
        Guarded { params: need.params, rows: need.rows }
    }

    /// What a subreport needs from what it is handed; `None` when which template it is cannot
    /// be told before the render.
    fn subreport(
        &mut self,
        call: &Call,
        location: Option<&Expr>,
        known: &BTreeMap<String, String>,
        depth: usize,
    ) -> Option<Guarded> {
        // No expression: nothing is filled.
        let Some(location) = location else { return Some(Guarded::default()) };
        let location = constant(location, known)?;
        if depth >= MAX_DEPTH {
            return None;
        }
        let report = self.store.load_report(&location).ok()?;
        let inner = passed(call, &report.parameters, known);
        let key = format!("{location}\u{0}{}\u{0}{inner:?}", call.queries());
        if let Some(g) = self.memo.get(&key) {
            return Some(g.clone());
        }
        let g = self.report(&report, call.queries(), &inner, depth + 1);
        self.memo.insert(key, g.clone());
        Some(g)
    }
}

/// The values a subreport or dataset run is handed that are known before the render, and the
/// defaults of its other parameters.
fn passed(call: &Call, parameters: &[Parameter], known: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut given = BTreeMap::new();
    let mut unknown = BTreeSet::new();
    for (name, e) in call.params {
        match constant(e, known) {
            Some(v) => {
                given.insert(name.clone(), v);
            }
            None => {
                unknown.insert(name.clone());
            }
        }
    }
    if call.map.is_some() {
        // A map may hand over any of them.
        unknown.extend(parameters.iter().map(|p| p.name.clone()).filter(|n| !given.contains_key(n)));
    }
    defaults(parameters, given, &unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(head: &str, query: Option<&str>, detail: &str) -> String {
        let query = query.map(|q| format!("<queryString><![CDATA[{q}]]></queryString>")).unwrap_or_default();
        format!(
            r#"<jasperReport name="r" pageWidth="400" pageHeight="800" columnWidth="400" leftMargin="0" rightMargin="0" topMargin="0" bottomMargin="0">{head}{query}<field name="f" class="java.lang.String"/><detail><band height="40">{detail}</band></detail></jasperReport>"#
        )
    }

    fn param(name: &str, default: Option<&str>) -> String {
        match default {
            Some(d) => format!(
                r#"<parameter name="{name}" class="java.lang.String"><defaultValueExpression><![CDATA[{d}]]></defaultValueExpression></parameter>"#
            ),
            None => format!(r#"<parameter name="{name}" class="java.lang.String"/>"#),
        }
    }

    const ELEMENT: &str = r#"<reportElement x="0" y="0" width="400" height="20"/>"#;

    fn subreport(location: &str, more: &str) -> String {
        format!(
            r#"<subreport>{ELEMENT}{more}<connectionExpression><![CDATA[$P{{REPORT_CONNECTION}}]]></connectionExpression><subreportExpression><![CDATA[{location}]]></subreportExpression></subreport>"#
        )
    }

    fn sub_param(name: &str, expr: &str) -> String {
        format!(
            r#"<subreportParameter name="{name}"><subreportParameterExpression><![CDATA[{expr}]]></subreportParameterExpression></subreportParameter>"#
        )
    }

    /// A subdataset `ds` whose query pastes FILTER, and a run of it handing FILTER `$P{FROM}`.
    const DATASET: &str = r#"<subDataset name="ds"><parameter name="FILTER" class="java.lang.String"/><queryString><![CDATA[SELECT name FROM people WHERE $P!{FILTER}]]></queryString><field name="name" class="java.lang.String"/></subDataset>"#;
    const RUN: &str = r#"<datasetRun subDataset="ds"><datasetParameter name="FILTER"><datasetParameterExpression><![CDATA[$P{FROM}]]></datasetParameterExpression></datasetParameter><connectionExpression><![CDATA[$P{REPORT_CONNECTION}]]></connectionExpression></datasetRun>"#;

    fn names(g: &Guarded) -> Vec<&str> {
        g.params.iter().map(String::as_str).collect()
    }

    /// The guarded inputs of `main`, with `files` beside it.
    fn of(main: &str, files: &[(&str, String)]) -> Guarded {
        static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ferroreport-guard-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        let g = guarded(&ferroreport::parse(main).unwrap(), std::slice::from_ref(&dir));
        std::fs::remove_dir_all(&dir).ok();
        g
    }

    #[test]
    fn the_main_query_and_its_defaults() {
        let main = report(
            &(param("A", None) + &param("B", Some("$P{A} + \"x\"")) + &param("C", None)),
            Some("SELECT * FROM t WHERE x = $P{C} ORDER BY $P!{B}"),
            "",
        );
        assert_eq!(of(&main, &[]), Guarded { params: ["A", "B"].map(String::from).into(), rows: false });
        // Nothing pasted, nothing guarded.
        assert_eq!(of(&report(&param("A", None), Some("SELECT * FROM t WHERE a = $P{A}"), ""), &[]), Guarded::default());
        // A resource bundle text is a parameter a request could send.
        let main = report(&param("B", Some("$R{order}")), Some("SELECT * FROM t ORDER BY $P!{B}"), "");
        assert_eq!(names(&of(&main, &[])), ["B", "REPORT_RESOURCE_BUNDLE"]);
    }

    #[test]
    fn tables_lists_and_charts_hand_their_parameters_to_their_queries() {
        let table = format!(
            r#"<componentElement>{ELEMENT}<jr:table xmlns:jr="http://jasperreports.sourceforge.net/jasperreports/components">{RUN}<jr:column width="400"><jr:detailCell height="20"><textField>{ELEMENT}<textFieldExpression><![CDATA[$F{{name}}]]></textFieldExpression></textField></jr:detailCell></jr:column></jr:table></componentElement>"#
        );
        let chart = format!(
            r#"<pieChart><chart>{ELEMENT}</chart><pieDataset><dataset>{RUN}</dataset><keyExpression><![CDATA[$F{{name}}]]></keyExpression><valueExpression><![CDATA[1]]></valueExpression></pieDataset><piePlot><plot/></piePlot></pieChart>"#
        );
        let head = format!("{DATASET}{}{}", param("FROM", None), param("OTHER", None));
        for element in [table, chart] {
            let g = of(&report(&head, None, &element), &[]);
            assert_eq!(names(&g), ["FROM"], "{element}");
            assert!(!g.rows);
        }
        // A dataset run that gets its rows elsewhere runs no query.
        let rows = RUN.replace(
            "<connectionExpression><![CDATA[$P{REPORT_CONNECTION}]]></connectionExpression>",
            "<dataSourceExpression><![CDATA[$P{ROWS}]]></dataSourceExpression>",
        );
        let list = format!(
            r#"<componentElement>{ELEMENT}<jr:list xmlns:jr="http://jasperreports.sourceforge.net/jasperreports/components">{rows}<jr:listContents height="20"/></jr:list></componentElement>"#
        );
        assert_eq!(of(&report(&head, None, &list), &[]), Guarded::default());
    }

    #[test]
    fn crosstab_parameters_count_for_what_is_inside() {
        let cell = subreport("\"people.jrxml\"", &sub_param("FILTER", "$P{X}"));
        let crosstab = format!(
            r#"<crosstab>{ELEMENT}<crosstabParameter name="X" class="java.lang.String"><parameterValueExpression><![CDATA[$P{{FROM}}]]></parameterValueExpression></crosstabParameter><rowGroup name="g" width="50"><bucket class="java.lang.String"><bucketExpression><![CDATA[$F{{f}}]]></bucketExpression></bucket><crosstabRowHeader><cellContents/></crosstabRowHeader></rowGroup><columnGroup name="c" height="20"><bucket class="java.lang.String"><bucketExpression><![CDATA[$F{{f}}]]></bucketExpression></bucket><crosstabColumnHeader><cellContents/></crosstabColumnHeader></columnGroup><measure name="m" class="java.lang.Integer" calculation="Count"><measureExpression><![CDATA[$F{{f}}]]></measureExpression></measure><crosstabCell width="60" height="20"><cellContents>{cell}</cellContents></crosstabCell></crosstab>"#
        );
        let people = report(&param("FILTER", None), Some("SELECT name FROM people WHERE $P!{FILTER}"), "");
        let g = of(&report(&param("FROM", None), None, &crosstab), &[("people.jrxml", people)]);
        assert!(g.params.contains("FROM"), "{g:?}");
    }

    #[test]
    fn subreports_are_followed_where_they_can_be() {
        let people = report(&param("FILTER", Some("\"1=1\"")), Some("SELECT name FROM people WHERE $P!{FILTER}"), "");
        let files = [("people.jrxml", people.clone())];
        let head = param("DIR", Some("\"\"")) + &param("FROM", None) + &param("ID", None);
        // Known: only what reaches FILTER, and DIR, which chooses the template.
        let known = subreport("$P{DIR} + \"people.jasper\"", &(sub_param("FILTER", "$P{FROM}") + &sub_param("ID", "$P{ID}")));
        assert_eq!(names(&of(&report(&head, None, &known), &files)), ["DIR", "FROM"]);
        // Not handed FILTER: its default; the name counts too, as REPORT_LOCALE is inherited.
        let alone = subreport("\"people.jrxml\"", &sub_param("ID", "$P{ID}"));
        assert_eq!(names(&of(&report(&head, None, &alone), &files)), ["FILTER"]);
        // Its rows from a data source: the source does not reach a query, the rows do not either.
        let rows = format!(
            r#"<subreport>{ELEMENT}<dataSourceExpression><![CDATA[$P{{ROWS}}]]></dataSourceExpression><subreportExpression><![CDATA["people.jrxml"]]></subreportExpression></subreport>"#
        );
        assert_eq!(of(&report(&head, None, &rows), &files), Guarded::default());
        // Not known before the render: everything it is handed.
        let unknown = subreport("$P{DIR}.trim() + \"people.jrxml\"", &sub_param("ID", "$P{ID}"));
        assert_eq!(names(&of(&report(&head, None, &unknown), &files)), ["DIR", "ID"]);
        let by_row = subreport("$F{f}", &sub_param("ID", "$P{ID}"));
        let g = of(&report(&head, Some("SELECT f FROM t"), &by_row), &files);
        assert!(g.rows && names(&g) == ["ID"], "{g:?}");
        // Missing: the same.
        assert_eq!(names(&of(&report(&head, None, &known), &[])), ["DIR", "FROM", "ID"]);
    }

    #[test]
    fn a_subreport_that_includes_itself_is_followed_as_far_as_it_renders() {
        let head = param("FILTER", Some("\"1=1\"")) + &param("NEXT", None);
        let looped = report(
            &head,
            Some("SELECT name FROM people WHERE $P!{FILTER}"),
            &subreport("\"self.jrxml\"", &sub_param("FILTER", "$P{NEXT}")),
        );
        let g = of(&looped, &[("self.jrxml", looped.clone())]);
        assert_eq!(names(&g), ["FILTER", "NEXT"]);
    }

    #[test]
    fn variables_and_return_values_are_followed() {
        let people = report(&param("FILTER", None), Some("SELECT name FROM people WHERE $P!{FILTER}"), "");
        let counter = report(&param("SEED", None), None, "");
        let head = param("A", None) + &param("B", None) + &param("C", None);
        let vars = r#"<variable name="v" class="java.lang.String"><variableExpression><![CDATA[$P{A} + $V{w}]]></variableExpression></variable><variable name="w" class="java.lang.String"><initialValueExpression><![CDATA[$P{B}]]></initialValueExpression></variable><variable name="back" class="java.lang.String"/>"#;
        let detail = subreport("\"people.jrxml\"", &sub_param("FILTER", "$V{v} + $V{back}"))
            + &format!(
                r#"<subreport>{ELEMENT}{}<subreportExpression><![CDATA["counter.jrxml"]]></subreportExpression><returnValue subreportVariable="REPORT_COUNT" toVariable="back"/></subreport>"#,
                sub_param("SEED", "$P{C}")
            );
        // Variables go after the fields.
        let main = report(&head, None, &detail).replace("<detail>", &format!("{vars}<detail>"));
        let g = of(&main, &[("people.jrxml", people), ("counter.jrxml", counter)]);
        assert_eq!(names(&g), ["A", "B", "C"]);
    }
}
