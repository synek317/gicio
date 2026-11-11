using System.Text.Json;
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

    /// <summary>Takes <paramref name="quantity"/> out of stock if there is enough of it.</summary>
    public bool TryReserve(Sku sku, Quantity quantity)
    {
        if (InStock(sku) < quantity.Value)
            return false;
        _stock[sku] -= quantity.Value;
        return true;
    }

    public IEnumerable<string> Describe() =>
        Sorted().Select(p => $"{p.Sku}  {p.Name,-22} {p.Price,14}  {_stock[p.Sku],4} in stock");

    public string DescribeAsJson() =>
        JsonSerializer.Serialize(
            Sorted().Select(p => new { sku = p.Sku.Value, name = p.Name, price = p.Price.Amount, stock = _stock[p.Sku] }),
            new JsonSerializerOptions { WriteIndented = true });

    private IEnumerable<Product> Sorted() => _products.Values.OrderBy(p => p.Sku.Value, StringComparer.Ordinal);
}
