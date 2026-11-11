using Warehouse.Domain;

namespace Warehouse;

/// <summary>Products and how many of each are in stock.</summary>
public sealed class Inventory
{
    private readonly Dictionary<Sku, Product> _products = new();
    private readonly Dictionary<Sku, int> _stock = new();

    public Inventory(IEnumerable<CatalogEntry> entries)
    {
        foreach (var (product, stock) in entries)
        {
            _products.Add(product.Sku, product);
            _stock.Add(product.Sku, stock);
        }
    }

    public Product Find(Sku sku) =>
        _products.TryGetValue(sku, out var product) ? product : throw new UnknownSkuException(sku);

    public int InStock(Sku sku) => _stock.TryGetValue(sku, out var stock) ? stock : throw new UnknownSkuException(sku);

    public void AddStock(Sku sku, Quantity quantity)
    {
        Find(sku);
        _stock[sku] += quantity.Value;
    }

    public IEnumerable<string> Describe() =>
        _products.Values
            .OrderBy(p => p.Sku.Value, StringComparer.Ordinal)
            .Select(p => $"{p.Sku}  {p.Name,-22} {p.Price,14}  {_stock[p.Sku],4} in stock");
}
