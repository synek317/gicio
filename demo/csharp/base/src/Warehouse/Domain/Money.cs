using System.Globalization;

namespace Warehouse.Domain;

/// <summary>An amount in Polish złoty, rounded to grosze.</summary>
public readonly record struct Money
{
    public static readonly Money Zero = new(0m);

    public decimal Amount { get; }

    public Money(decimal amount)
    {
        if (amount < 0)
            throw new ArgumentOutOfRangeException(nameof(amount), amount, "Money cannot be negative.");
        Amount = Math.Round(amount, 2, MidpointRounding.AwayFromZero);
    }

    public static Money Parse(string raw) =>
        decimal.TryParse(raw.Trim(), NumberStyles.Number, CultureInfo.InvariantCulture, out var amount)
            ? new Money(amount)
            : throw new FormatException($"Not an amount: '{raw}'.");

    public static Money operator +(Money a, Money b) => new(a.Amount + b.Amount);
    public static Money operator -(Money a, Money b) => new(a.Amount - b.Amount);
    public static Money operator *(Money a, int times) => new(a.Amount * times);
    public static Money operator *(Money a, decimal rate) => new(a.Amount * rate);

    public override string ToString() => Amount.ToString("N2", CultureInfo.InvariantCulture) + " PLN";
}
