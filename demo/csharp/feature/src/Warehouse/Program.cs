using Warehouse;
using Warehouse.Domain;
using Warehouse.Orders;

const string Usage = """
    usage:
      warehouse list [--json]                                show products and stock
      warehouse add-stock SKU QUANTITY                       record a delivery
      warehouse place-order SKU:QUANTITY... [--coupon CODE]  order products
    """;

try
{
    var inventory = new Inventory(Catalog.Load(Path.Combine(AppContext.BaseDirectory, "products.csv")));
    switch (args)
    {
        case ["list"]:
            foreach (var line in inventory.Describe())
                Console.WriteLine(line);
            return 0;

        case ["list", "--json"]:
            Console.WriteLine(inventory.DescribeAsJson());
            return 0;

        case ["add-stock", var rawSku, var rawQuantity]:
            var sku = Sku.Parse(rawSku);
            inventory.AddStock(sku, Quantity.Parse(rawQuantity));
            Console.WriteLine($"{sku}: {inventory.InStock(sku)} in stock");
            return 0;

        case ["place-order", .. var rest] when rest.Length > 0:
            var coupon = CouponOf(rest);
            var lines = rest.Where(a => a.Contains(':')).Select(OrderLine.Parse).ToList();
            var service = new OrderService(inventory, new DiscountPolicy(), new OrderLog("orders.log"));
            var order = await service.PlaceOrderAsync(lines, coupon);
            Console.WriteLine($"Order {order.Id}");
            Console.WriteLine($"  subtotal  {order.Subtotal,14}");
            Console.WriteLine($"  discount  {order.Discount,14}");
            Console.WriteLine($"  total     {order.Total,14}");
            return 0;

        default:
            Console.Error.WriteLine(Usage);
            return 1;
    }
}
catch (Exception e) when (e is FormatException or ArgumentException or UnknownSkuException or OutOfStockException)
{
    Console.Error.WriteLine($"warehouse: {e.Message}");
    return 1;
}

static string? CouponOf(string[] args)
{
    var at = Array.IndexOf(args, "--coupon");
    return at >= 0 && at + 1 < args.Length ? args[at + 1] : null;
}
