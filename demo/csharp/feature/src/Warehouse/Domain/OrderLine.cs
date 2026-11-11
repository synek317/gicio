namespace Warehouse.Domain;

/// <summary>One product of an order, written on the command line as <c>SKU:QUANTITY</c>.</summary>
public sealed record OrderLine( Sku Sku, Quantity Quantity )
{
    public static OrderLine Parse(string raw)
    {
            var parts = raw.Split(':');
        return new OrderLine(Sku.Parse(parts[0]),Quantity.Of(int.Parse(parts[1])));
    }

    public override string ToString() => $"{Sku}:{Quantity}";
}
