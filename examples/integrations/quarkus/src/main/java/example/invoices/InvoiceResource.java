package example.invoices;

import io.github.cristianencarnacion.ferroreport.Ferroreport;
import io.github.cristianencarnacion.ferroreport.Format;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.ws.rs.BadRequestException;
import jakarta.ws.rs.NotFoundException;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.QueryParam;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import jakarta.ws.rs.core.StreamingOutput;
import java.io.IOException;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.time.LocalDate;
import java.util.List;
import java.util.Map;

@Path("/invoices")
@ApplicationScoped
public class InvoiceResource {
    private static final String XLSX =
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    private final Ferroreport engine = Ferroreport.local();
    private final String template;

    public InvoiceResource() throws IOException {
        template = new String(
                Thread.currentThread().getContextClassLoader()
                        .getResourceAsStream("reports/invoice.jrxml")
                        .readAllBytes(),
                StandardCharsets.UTF_8);
    }

    @GET
    @Path("{id}")
    public Response invoice(@PathParam("id") long id, @QueryParam("format") String format) {
        if (id != 1) {
            throw new NotFoundException();
        }
        String selected = format == null || format.isBlank() ? "pdf" : format;
        Format output = switch (selected) {
            case "pdf" -> Format.PDF;
            case "xlsx" -> Format.XLSX;
            default -> throw new BadRequestException("Use pdf or xlsx");
        };
        List<Map<String, Object>> rows = List.of(Map.of(
                "sku", "P-1",
                "description", "Notebook",
                "qty", 2,
                "price", new BigDecimal("4.50"),
                "discount", BigDecimal.ZERO));
        StreamingOutput body = stream -> engine.source(template)
                .rows(rows)
                .param("COMPANY", "Example Stationery")
                .param("INVOICE_NO", "INV-1")
                .param("CUSTOMER", "Example Books")
                .param("ISSUED", LocalDate.of(2026, 1, 15))
                .param("TAX_RATE", new BigDecimal("0.10"))
                .format(output)
                .renderTo(stream);
        return Response.ok(body, output == Format.PDF ? "application/pdf" : XLSX)
                .header(HttpHeaders.CONTENT_DISPOSITION, "attachment; filename=invoice-" + id + "." + selected)
                .build();
    }
}
