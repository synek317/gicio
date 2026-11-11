using Warehouse.Domain;
using Warehouse.Orders;
using static Warehouse.Tests.InventoryTests;

namespace Warehouse.Tests;

public class OrderServiceTests
{
    private static OrderService Service(Inventory inventory) =>
        new(inventory, new DiscountPolicy(), new OrderLog(Path.GetTempFileName()));

    [Fact]
    public async Task Places_an_order_and_takes_it_out_of_stock()
    {
        var inventory = Sample();
        var order = await Service(inventory).PlaceOrderAsync([new OrderLine(Keyboard, Quantity.Of(2))], "WELCOME10");

        Assert.Equal(new Money(698m), order.Subtotal);
        Assert.Equal(new Money(69.80m), order.Discount);
        Assert.Equal(10, inventory.InStock(Keyboard));
    }

    [Fact]
    public async Task Large_orders_get_ten_percent_off()
    {
        var order = await Service(Sample()).PlaceOrderAsync([new OrderLine(Screen, Quantity.Of(1))], "none");

        Assert.Equal(new Money(129.90m), order.Discount);
    }

    [Fact]
    public async Task Rejects_orders_when_stock_is_short()
    {
        var inventory = Sample();

        await Assert.ThrowsAsync<OutOfStockException>(
            () => Service(inventory).PlaceOrderAsync([new OrderLine(Screen, Quantity.Of(6))], "none"));
    }

    [Fact]
    public void Parses_order_lines() =>
        Assert.Equal(new OrderLine(Keyboard, Quantity.Of(3)), OrderLine.Parse("kbd-001:3"));
}
