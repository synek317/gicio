namespace Warehouse.Domain;

public sealed record Product(Sku Sku, string Name, Money Price);
