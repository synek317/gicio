// What the "AI" says and does in the warehouse demo (demo/csharp, C#), written down once so every
// recording is the same. Lines are found by a piece of their text (`at`). The spoilers it plays out
// are in demo/README.md.
(() => {
  const W = 'src/Warehouse';
  window.__demoScript = {
    lsp: { server: 'csharp-ls', extensions: ['cs'] },
    plan: {
      log: ['💭 thinking…', `🔧 Read ${W}/Program.cs`, `🔧 Read ${W}/Orders/OrderService.cs`, '🔧 Grep TryReserve|coupon', '💭 thinking…'],
      steps: [
        {
          group: 'Orders',
          title: 'Order and order line types',
          summary: 'An order line is `SKU:QUANTITY` from the command line; an order keeps its prices.',
          hunks: [{ path: `${W}/Domain/Order.cs` }, { path: `${W}/Domain/OrderLine.cs` }, { path: `${W}/Domain/OutOfStockException.cs` }],
          notes: [{ path: `${W}/Domain/OrderLine.cs`, at: 'int.Parse(parts[1])', text: '`KBD-001` (no quantity) or `KBD-001:x` throws a raw `IndexOutOfRangeException` or `FormatException` without saying which argument is wrong.' }],
        },
        {
          group: 'Orders',
          title: 'Placing an order',
          summary: 'Reserves the stock of each line, prices the order and logs it.',
          hunks: [{ path: `${W}/Orders/OrderService.cs` }, { path: `${W}/Inventory.cs`, has: 'TryReserve' }],
          notes: [{ path: `${W}/Orders/OrderService.cs`, at: 'inventory.TryReserve', text: 'Stock is taken line by line: when a later line is out of stock, the earlier lines stay taken out.' }],
        },
        {
          group: 'Orders',
          title: 'Discounts and coupons',
          summary: '10% off large orders, plus a coupon.',
          hunks: [{ path: `${W}/Orders/DiscountPolicy.cs` }],
          notes: [{ path: `${W}/Orders/DiscountPolicy.cs`, at: '// TODO: read these from coupons.csv', text: 'Coupons are hard-coded, and an unknown code is ignored; the description asks for `coupons.csv` and an error.' }],
        },
        {
          group: 'Orders',
          title: 'Order log',
          summary: 'Appends each placed order to `orders.log`.',
          hunks: [{ path: `${W}/Orders/OrderLog.cs` }],
          notes: [{ path: `${W}/Orders/OrderLog.cs`, at: 'catch (Exception ex)', text: 'Every error writing the log is swallowed, so a lost order leaves no trace.' }],
        },
        {
          title: '`place-order` and `list --json` commands',
          summary: 'Wires orders into the command line and adds a JSON listing.',
          hunks: [{ path: `${W}/Program.cs` }, { path: `${W}/Inventory.cs` }],
          notes: [],
        },
        {
          title: 'Tests for orders',
          summary: 'xUnit tests of `OrderService`.',
          hunks: [{ path: 'tests/Warehouse.Tests/OrderServiceTests.cs' }],
          notes: [{ path: 'tests/Warehouse.Tests/OrderServiceTests.cs', at: '"none"', text: 'The tests pass `"none"` as the coupon, which hides the crash of an order without one.' }],
        },
      ],
    },

    answers: [],
    fallbackAnswer: { log: ['💭 thinking…', `🔧 Read ${W}/Orders/OrderService.cs`], answer: 'Looks fine to me: nothing in the change contradicts it.' },
    later: [],

    /** Fixes of findings, recognised by a piece of the finding's title. */
    fixes: [
      {
        when: 'CS8602',
        log: ['💭 thinking…', `🔧 Read ${W}/Orders/DiscountPolicy.cs`, `🔧 Edit ${W}/Orders/DiscountPolicy.cs`, '🔧 Bash dotnet build', '💬 Orders without a coupon no longer crash'],
        edit: {
          title: 'Orders without a coupon no longer crash',
          path: `${W}/Orders/DiscountPolicy.cs`,
          replace: [['        if (Coupons.TryGetValue(coupon.ToUpperInvariant(), out var couponRate))', '        if (coupon is not null && Coupons.TryGetValue(coupon.ToUpperInvariant(), out var couponRate))']],
        },
      },
    ],

    intent: {
      log: ['💭 thinking…', `🔧 Read ${W}/Orders/DiscountPolicy.cs`, '🔧 Grep coupons.csv', `🔧 Read ${W}/Inventory.cs`, '💭 thinking…'],
      requirements: [
        { text: '`warehouse place-order SKU:QUANTITY… [--coupon CODE]` places an order', verdict: 'done', note: 'The command parses the lines and the coupon and prints the totals.', evidence: [{ path: `${W}/Program.cs`, at: 'case ["place-order"' }] },
        { text: 'An order short of stock is rejected as a whole, nothing taken out of stock', verdict: 'partial', note: 'It is rejected, but the lines reserved before the short one stay taken out of stock.', evidence: [{ path: `${W}/Orders/OrderService.cs`, at: 'inventory.TryReserve' }] },
        { text: 'Orders over 1000 PLN get 10% off', verdict: 'partial', note: '`>=`: an order of exactly 1000 PLN gets the discount too.', evidence: [{ path: `${W}/Orders/DiscountPolicy.cs`, at: '>= LargeOrderThreshold' }] },
        { text: 'Coupons are read from `coupons.csv`; an unknown code is an error', verdict: 'missing', note: 'Two coupons are hard-coded and an unknown code is silently ignored.', evidence: [{ path: `${W}/Orders/DiscountPolicy.cs`, at: '// TODO: read these from coupons.csv' }] },
        { text: 'Every placed order is appended to `orders.log`', verdict: 'done', note: 'One line per order, with its lines and total.', evidence: [{ path: `${W}/Orders/OrderLog.cs`, at: 'File.AppendAllText' }] },
        { text: 'The inventory is safe to use from several threads at once', verdict: 'missing', note: '`TryReserve` checks and then subtracts on a plain `Dictionary`, without a lock.', evidence: [{ path: `${W}/Inventory.cs`, at: 'if (InStock(sku) < quantity.Value)' }] },
      ],
      beyond: [{ path: `${W}/Inventory.cs`, at: 'public string DescribeAsJson()', title: '`list --json` was not asked for', detail: 'The description has no JSON output; it is more code to review and maintain.' }],
    },

    aiReview: {
      log: ['💭 thinking…', `🔧 Read ${W}/Orders/OrderService.cs`, `🔧 Read ${W}/Inventory.cs`, '💭 thinking…'],
      findings: [
        { severity: 'error', path: `${W}/Orders/OrderService.cs`, at: 'inventory.TryReserve', title: 'A rejected order keeps the stock it reserved', detail: 'When line 3 is out of stock, lines 1 and 2 have already been taken out of stock and are never put back.' },
        { severity: 'warning', path: `${W}/Orders/OrderLog.cs`, at: 'catch (Exception ex)', title: 'Errors writing orders.log are swallowed', detail: 'A full disk or a locked file loses the order without a word.' },
      ],
    },

    tools: {
      dotnetBuild: {
        title: 'dotnet build',
        source: 'dotnet',
        log: ['$ dotnet build -nologo', 'Restore complete', 'Warehouse -> bin/Debug/net10.0/Warehouse.dll'],
        message: 'dotnet build: 3 warnings, shown as findings',
        findings: [
          { severity: 'warning', path: `${W}/Orders/DiscountPolicy.cs`, at: 'coupon.ToUpperInvariant()', title: 'CS8602: Dereference of a possibly null reference', detail: '`coupon` is null for every order without `--coupon`, so this throws.' },
          { severity: 'warning', path: `${W}/Orders/OrderLog.cs`, at: 'catch (Exception ex)', title: "CS0168: The variable 'ex' is declared but never used", detail: 'The exception is caught and dropped.' },
          { severity: 'warning', path: `${W}/Orders/OrderService.cs`, at: 'public async Task<Order> PlaceOrderAsync', title: "CS1998: This async method lacks 'await' operators", detail: 'It runs synchronously.' },
        ],
      },
    },

    commitMessage: 'Add orders\n\n`warehouse place-order SKU:QTY... [--coupon CODE]` places an order with\nthe large-order discount and coupons, and logs it to orders.log.',
  };
})();
