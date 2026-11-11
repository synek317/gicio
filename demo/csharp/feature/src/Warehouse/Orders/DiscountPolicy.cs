using Warehouse.Domain;

namespace Warehouse.Orders;

/// <summary>Works out the discount of an order: 10% for large orders, plus a coupon if there is one.</summary>
public sealed class DiscountPolicy
{
    private static readonly Money LargeOrderThreshold = new(1000m);
    private const decimal LargeOrderRate = 0.10m;

    // TODO: read these from coupons.csv
    private static readonly Dictionary<string, decimal> Coupons = new()
    {
        ["WELCOME10"] = 0.10m,
        ["BLACKFRIDAY"] = 0.25m,
    };

    public Money DiscountFor(Money subtotal, string? coupon)
    {
        var rate = subtotal.Amount >= LargeOrderThreshold.Amount ? LargeOrderRate : 0m;
        if (Coupons.TryGetValue(coupon.ToUpperInvariant(), out var couponRate))
            rate += couponRate;
        return subtotal * rate;
    }
}
