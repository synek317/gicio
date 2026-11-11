namespace Warehouse.Domain;

/// <summary>A number of items: always at least one.</summary>
public readonly record struct Quantity
{
    public int Value { get; }

    private Quantity(int value) => Value = value;

    public static Quantity Of(int value) =>
        value >= 1 ? new Quantity(value) : throw new ArgumentOutOfRangeException(nameof(value), value, "A quantity must be at least 1.");

    public static Quantity Parse(string raw) =>
        int.TryParse(raw.Trim(), out var value) ? Of(value) : throw new FormatException($"Not a quantity: '{raw}'.");

    public override string ToString() => Value.ToString();
}
