using Warehouse;
using Warehouse.Domain;

const string Usage = """
    usage:
      warehouse list                    show products and stock
      warehouse add-stock SKU QUANTITY  record a delivery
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

        case ["add-stock", var rawSku, var rawQuantity]:
            var sku = Sku.Parse(rawSku);
            inventory.AddStock(sku, Quantity.Parse(rawQuantity));
            Console.WriteLine($"{sku}: {inventory.InStock(sku)} in stock");
            return 0;

        default:
            Console.Error.WriteLine(Usage);
            return 1;
    }
}
catch (Exception e) when (e is FormatException or ArgumentException or UnknownSkuException)
{
    Console.Error.WriteLine($"warehouse: {e.Message}");
    return 1;
}
