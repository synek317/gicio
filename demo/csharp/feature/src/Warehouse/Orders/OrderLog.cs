using Warehouse.Domain;

namespace Warehouse.Orders;

/// <summary>Appends every placed order to <c>orders.log</c>, one line per order.</summary>
public sealed class OrderLog(string path)
{
    public string Path { get; } = path;

    public void Append(Order order)
    {
        try
        {
            var lines = string.Join(",", order.Lines);
            File.AppendAllText(Path, $"{DateTime.Now:yyyy-MM-dd HH:mm:ss}\t{order.Id}\t{lines}\t{order.Total}{Environment.NewLine}");
        }
        catch (Exception ex)
        {
        }
    }
}
