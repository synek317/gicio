using System.Text.RegularExpressions;

namespace Warehouse.Domain;

/// <summary>A stock keeping unit such as <c>KBD-001</c>: three capital letters, a dash and three digits.</summary>
public readonly partial record struct Sku
{
    public string Value { get; }

    private Sku(string value) => Value = value;

    public static Sku Parse(string raw)
    {
        var value = raw.Trim().ToUpperInvariant();
        if (!Pattern().IsMatch(value))
            throw new FormatException($"Not a SKU: '{raw}' (expected something like KBD-001).");
        return new Sku(value);
    }

    public override string ToString() => Value;

    [GeneratedRegex(@"^[A-Z]{3}-\d{3}$")]
    private static partial Regex Pattern();
}
