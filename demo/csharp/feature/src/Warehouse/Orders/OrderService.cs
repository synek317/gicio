using Warehouse.Domain;

namespace Warehouse.Orders;

/// <summary>Places orders: takes the products out of stock, prices them and logs the order.</summary>
public sealed class OrderService(Inventory inventory, DiscountPolicy discounts, OrderLog log)
{
    public async Task<Order> PlaceOrderAsync(IReadOnlyList<OrderLine> lines, string? coupon)
    {
        if (lines.Count == 0)
            throw new ArgumentException("An order needs at least one product.", nameof(lines));

        var subtotal = Money.Zero;
        foreach (var line in lines)
        {
            var product = inventory.Find(line.Sku);
            if (!inventory.TryReserve(line.Sku, line.Quantity))
                throw new OutOfStockException(line.Sku, line.Quantity, inventory.InStock(line.Sku));
            subtotal += product.Price * line.Quantity.Value;
        }

        var order = new Order(Guid.NewGuid(), lines, subtotal, discounts.DiscountFor(subtotal, coupon), coupon);
        log.Append(order);
        return order;
    }
}
