namespace Warehouse.Domain;

/// <summary>A placed order with its prices worked out.</summary>
public sealed record Order(
    Guid Id,
    IReadOnlyList<OrderLine> Lines,
    Money Subtotal,
    Money Discount,
    string? Coupon)
{
    public Money Total => Subtotal - Discount;
}
