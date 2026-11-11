using Warehouse.Domain;

namespace Warehouse.Tests;

public class InventoryTests
{
    internal static readonly Sku Keyboard = Sku.Parse("KBD-001");
    internal static readonly Sku Screen = Sku.Parse("MON-003");

    internal static Inventory Sample() => new([
        new CatalogEntry(new Product(Keyboard, "Mechanical keyboard", new Money(349m)), 12),
        new CatalogEntry(new Product(Screen, "Monitor 27 inch", new Money(1299m)), 5),
    ]);

    [Fact]
    public void AddStock_increases_the_stock()
    {
        var inventory = Sample();
        inventory.AddStock(Keyboard, Quantity.Of(3));
        Assert.Equal(15, inventory.InStock(Keyboard));
    }

    [Fact]
    public void Unknown_products_are_reported()
    {
        Assert.Throws<UnknownSkuException>(() => Sample().InStock(Sku.Parse("XYZ-999")));
    }

    [Theory]
    [InlineData("kbd-001", "KBD-001")]
    [InlineData(" MON-003 ", "MON-003")]
    public void Sku_is_normalised(string raw, string expected) => Assert.Equal(expected, Sku.Parse(raw).Value);

    [Theory]
    [InlineData("KBD001")]
    [InlineData("KB-001")]
    [InlineData("")]
    public void Invalid_skus_are_rejected(string raw) => Assert.Throws<FormatException>(() => Sku.Parse(raw));

    [Fact]
    public void Money_rounds_to_grosze() => Assert.Equal(10.01m, new Money(10.005m).Amount);
}
