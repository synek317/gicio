using Warehouse.Domain;

namespace Warehouse;

/// <summary>A product with the stock it starts with.</summary>
public sealed record CatalogEntry(Product Product, int Stock);

/// <summary>Reads <c>products.csv</c>: <c>sku,name,price,stock</c> with a header line.</summary>
public static class Catalog
{
    public static IReadOnlyList<CatalogEntry> Load(string path) =>
        File.ReadLines(path).Skip(1).Select((line, i) => ParseLine(line, i + 2, path)).ToList();

    private static CatalogEntry ParseLine(string line, int lineNumber, string path)
    {
        var fields = line.Split(',');
        if (fields.Length != 4)
            throw new FormatException($"{path}:{lineNumber}: expected 4 fields, found {fields.Length}.");
        var product = new Product(Sku.Parse(fields[0]), fields[1].Trim(), Money.Parse(fields[2]));
        if (!int.TryParse(fields[3], out var stock) || stock < 0)
            throw new FormatException($"{path}:{lineNumber}: invalid stock '{fields[3]}'.");
        return new CatalogEntry(product, stock);
    }
}
