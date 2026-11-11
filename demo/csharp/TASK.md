Add orders to the warehouse.

- `warehouse place-order SKU:QUANTITY [SKU:QUANTITY...] [--coupon CODE]` places an order.
- An order is rejected as a whole when any of its products is out of stock; nothing is taken out of
  stock then.
- Orders over 1000 PLN get 10% off.
- Coupon codes and their discounts are read from `coupons.csv`; an unknown code is an error.
- Every placed order is appended to `orders.log`, one line per order.
- The inventory must be safe to use from several threads at once (the HTTP API will call it
  concurrently).
