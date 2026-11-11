namespace Warehouse.Domain;

public sealed class OutOfStockException(Sku sku, Quantity wanted, int inStock)
    : Exception($"Not enough {sku}: {wanted} ordered, {inStock} in stock.")
{
    public Sku Sku { get; } = sku;
    public Quantity Wanted { get; } = wanted;
    public int InStock { get; } = inStock;
}
