namespace Warehouse.Domain;

public sealed class UnknownSkuException(Sku sku) : Exception($"There is no product {sku}.")
{
    public Sku Sku { get; } = sku;
}
