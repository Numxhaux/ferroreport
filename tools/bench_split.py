#!/usr/bin/env python3
"""Time of a long table or subreport split over many pages, at 1,000, 5,000 and 20,000 rows.

Each case is one detail band holding a table or a subreport whose rows run over many pages
(the page and rows of fixtures 70 and 73: about 16 rows a page), in three forms:

  plain    column headers and rows only
  footers  a column footer (table) or page footer (subreport) showing a running total, so the
           footer printed on each page differs from the others
  page     variables reset on each page (resetType="Page" and "Column"), shown in the rows and
           footers, so the content is filled again where the page breaks (fixture 73)

The time is the wall time of a command-line render to PDF, process start to file written, the
best of --runs. With --old, a second binary is timed on the same templates, and the PDFs of
the two are compared byte for byte (both are rendered with the same --now).

Usage: tools/bench_split.py [--bin target/release/ferroreport] [--old other/ferroreport]
                            [--rows 1000,5000,20000] [--runs 1] [--only table-page,...]
"""

import argparse
import filecmp
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

HEAD = """<?xml version="1.0" encoding="UTF-8"?>
<jasperReport xmlns="http://jasperreports.sourceforge.net/jasperreports" xmlns:jr="http://jasperreports.sourceforge.net/jasperreports/components" name="{name}" pageWidth="{pw}" pageHeight="{ph}" columnWidth="{cw}" leftMargin="{m}" rightMargin="{m}" topMargin="{m}" bottomMargin="{m}">
\t<style name="Base" isDefault="true" fontName="DejaVu Sans" fontSize="8"/>
\t<style name="Head" mode="Opaque" backcolor="#DDDDDD" isBold="true"/>
\t<style name="Foot" mode="Opaque" backcolor="#EEF3FA"/>
"""

VARIABLES = {
    "plain": "",
    "footers": """\t\t<variable name="total" class="java.lang.Integer" calculation="Sum"><variableExpression><![CDATA[$F{amount}]]></variableExpression></variable>
""",
    "page": """\t\t<variable name="total" class="java.lang.Integer" calculation="Sum"><variableExpression><![CDATA[$F{amount}]]></variableExpression></variable>
\t\t<variable name="pageTotal" class="java.lang.Integer" resetType="Page" calculation="Sum"><variableExpression><![CDATA[$F{amount}]]></variableExpression></variable>
\t\t<variable name="columnTotal" class="java.lang.Integer" resetType="Column" calculation="Sum"><variableExpression><![CDATA[$F{amount}]]></variableExpression></variable>
""",
}


def cell(x, w, height, expr, style="", align="Left", static=False):
    style = f' style="{style}"' if style else ""
    pad = "leftPadding" if align == "Left" else "rightPadding"
    content = f"<text><![CDATA[{expr}]]></text>" if static else f"<textFieldExpression><![CDATA[{expr}]]></textFieldExpression>"
    tag = "staticText" if static else "textField"
    return (
        f'<{tag}><reportElement x="{x}" y="0" width="{w}" height="{height}"{style}/><box {pad}="3"/>'
        f'<textElement textAlignment="{align}"/>{content}</{tag}>'
    )


def columns(form):
    """(width, header, detail expression, footer expression or None) of each column."""
    cols = [(110, "Item", "$F{name}", None), (60, "Amt", "$F{amount}", None)]
    if form == "footers":
        cols += [(60, "Total", "$V{total}", '"S" + $V{total}')]
        cols[0] = (110, "Item", "$F{name}", "Column footer")
    elif form == "page":
        cols += [
            (60, "Total", "$V{total}", '"S" + $V{total}'),
            (60, "Page", "$V{pageTotal}", '"P" + $V{pageTotal}'),
            (60, "Col", "$V{columnTotal}", '"C" + $V{columnTotal}'),
        ]
        cols[0] = (110, "Item", "$F{name}", "Column footer")
    return cols


def table_report(form):
    out = HEAD.format(name="split_table", pw=420, ph=320, cw=380, m=20)
    out += '\t<subDataset name="items">\n\t\t<field name="name" class="java.lang.String"/>\n'
    out += '\t\t<field name="amount" class="java.lang.Integer"/>\n' + VARIABLES[form] + "\t</subDataset>\n"
    out += '\t<field name="items" class="java.util.List"/>\n\t<detail>\n\t\t<band height="40">\n\t\t\t<componentElement>\n'
    out += '\t\t\t\t<reportElement x="0" y="0" width="380" height="40"/>\n\t\t\t\t<jr:table>\n'
    out += '\t\t\t\t\t<datasetRun subDataset="items"><dataSourceExpression><![CDATA[new net.sf.jasperreports.engine.data.JRMapCollectionDataSource($F{items})]]></dataSourceExpression></datasetRun>\n'
    for w, head, detail, foot in columns(form):
        align = "Left" if detail == "$F{name}" else "Right"
        out += f'\t\t\t\t\t<jr:column width="{w}">\n'
        out += f'\t\t\t\t\t\t<jr:columnHeader height="16">{cell(0, w, 16, head, "Head", align, True)}</jr:columnHeader>\n'
        if foot is not None:
            static = not foot.startswith('"')
            out += f'\t\t\t\t\t\t<jr:columnFooter height="16">{cell(0, w, 16, foot, "Foot", align, static)}</jr:columnFooter>\n'
        out += f'\t\t\t\t\t\t<jr:detailCell height="14">{cell(0, w, 14, detail, "", align)}</jr:detailCell>\n'
        out += "\t\t\t\t\t</jr:column>\n"
    out += "\t\t\t\t</jr:table>\n\t\t\t</componentElement>\n\t\t</band>\n\t</detail>\n"
    out += PAGE_FOOTER + "</jasperReport>\n"
    return out


PAGE_FOOTER = """\t<pageFooter>
\t\t<band height="14">
\t\t\t<textField><reportElement x="0" y="0" width="380" height="14"/><textElement textAlignment="Right"/><textFieldExpression><![CDATA["Page " + $V{PAGE_NUMBER}]]></textFieldExpression></textField>
\t\t</band>
\t</pageFooter>
"""


def subreport_reports(form):
    master = HEAD.format(name="split_subreport", pw=420, ph=320, cw=380, m=20)
    master += '\t<field name="items" class="java.util.List"/>\n\t<detail>\n\t\t<band height="40">\n\t\t\t<subreport>\n'
    master += '\t\t\t\t<reportElement x="0" y="0" width="380" height="40"/>\n'
    master += "\t\t\t\t<dataSourceExpression><![CDATA[new net.sf.jasperreports.engine.data.JRMapCollectionDataSource($F{items})]]></dataSourceExpression>\n"
    master += '\t\t\t\t<subreportExpression><![CDATA["lines.jasper"]]></subreportExpression>\n'
    master += "\t\t\t</subreport>\n\t\t</band>\n\t</detail>\n" + PAGE_FOOTER + "</jasperReport>\n"
    sub = HEAD.format(name="lines", pw=380, ph=800, cw=380, m=0)
    sub += '\t<field name="name" class="java.lang.String"/>\n\t<field name="amount" class="java.lang.Integer"/>\n'
    sub += VARIABLES[form].replace("\t\t<variable", "\t<variable")
    cols = columns(form)
    x = 0
    header, detail, footer = [], [], []
    for w, head, expr, foot in cols:
        align = "Left" if expr == "$F{name}" else "Right"
        header.append(cell(x, w, 16, head, "Head", align, True))
        detail.append(cell(x, w, 14, expr, "", align))
        if foot is not None:
            footer.append(cell(x, w, 16, foot, "Foot", align, not foot.startswith('"')))
        x += w
    sub += '\t<columnHeader><band height="16">' + "".join(header) + "</band></columnHeader>\n"
    sub += '\t<detail><band height="14">' + "".join(detail) + "</band></detail>\n"
    if footer:
        sub += '\t<pageFooter><band height="16">' + "".join(footer) + "</band></pageFooter>\n"
    sub += "</jasperReport>\n"
    return master, sub


def data(rows):
    items = [{"name": f"Item {i + 1:05}", "amount": (i * 37) % 50 + 1} for i in range(rows)]
    return [{"items": items}]


def render(binary, report, data_file, out):
    cmd = [str(binary), "render", str(report), "-d", str(data_file), "-o", str(out), "-q", "--now", "2026-01-01T00:00:00"]
    t0 = time.perf_counter()
    p = subprocess.run(cmd, capture_output=True, text=True)
    wall = time.perf_counter() - t0
    if p.returncode != 0:
        raise SystemExit(f"command failed: {' '.join(cmd)}\n{p.stderr}")
    return wall


def pages(pdf):
    p = subprocess.run(["pdfinfo", str(pdf)], capture_output=True, text=True)
    for line in p.stdout.splitlines():
        if line.startswith("Pages:"):
            return int(line.split()[1])
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default=str(ROOT / "target" / "release" / "ferroreport"))
    ap.add_argument("--old")
    ap.add_argument("--rows", default="1000,5000,20000")
    ap.add_argument("--runs", type=int, default=1)
    ap.add_argument("--only", help="comma-separated cases, e.g. table-page,subreport-plain")
    ap.add_argument("--json", help="write the results here")
    args = ap.parse_args()
    rows = [int(r) for r in args.rows.split(",")]
    only = set(args.only.split(",")) if args.only else None
    engines = [("new", Path(args.bin))] + ([("old", Path(args.old))] if args.old else [])
    results = []
    same = True
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for kind in ["table", "subreport"]:
            for form in ["plain", "footers", "page"]:
                case = f"{kind}-{form}"
                if only and case not in only:
                    continue
                d = tmp / case
                d.mkdir()
                if kind == "table":
                    (d / "report.jrxml").write_text(table_report(form))
                else:
                    master, sub = subreport_reports(form)
                    (d / "report.jrxml").write_text(master)
                    (d / "lines.jrxml").write_text(sub)
                for n in rows:
                    data_file = d / f"data-{n}.json"
                    data_file.write_text(json.dumps(data(n)))
                    row = {"case": case, "rows": n}
                    for name, binary in engines:
                        out = d / f"{name}-{n}.pdf"
                        row[name] = min(render(binary, d / "report.jrxml", data_file, out) for _ in range(args.runs))
                    row["pages"] = pages(d / f"new-{n}.pdf")
                    if args.old:
                        row["identical"] = filecmp.cmp(d / f"new-{n}.pdf", d / f"old-{n}.pdf", shallow=False)
                        same &= row["identical"]
                    results.append(row)
                    line = f"{case:18} {n:>6} rows {row['pages'] or '?':>5} pages  new {row['new']:8.2f} s"
                    if args.old:
                        line += f"  old {row['old']:8.2f} s  {'identical' if row['identical'] else 'DIFFERENT'}"
                    print(line, flush=True)
    if args.json:
        Path(args.json).write_text(json.dumps(results, indent=1) + "\n")
    if not same:
        sys.exit(1)


if __name__ == "__main__":
    main()
