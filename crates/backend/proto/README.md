# Finam Trade API gRPC

Wire-compatible subset of the official schemas, reviewed on 2026-11-04:

- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/auth/auth_service.proto
- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/marketdata/marketdata_service.proto
- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/orders/orders_service.proto
- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/accounts/accounts_service.proto
- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/assets/assets_service.proto
- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/trade.proto
- https://github.com/FinamWeb/finam-trade-api/blob/main/proto/grpc/tradeapi/v1/side.proto
- https://github.com/googleapis/googleapis/blob/master/google/type/decimal.proto
- https://github.com/googleapis/googleapis/blob/master/google/type/money.proto
- https://github.com/googleapis/googleapis/blob/master/google/type/interval.proto

Includes authentication, order book streaming, order/trade/account subscriptions,
and unary PlaceOrder/CancelOrder/GetAssetParams/Schedule. Package names, RPC names
and field numbers match Finam. HTTP/OpenAPI annotations and unused messages are
omitted; unused TokenDetails field 3 is reserved.
SL/TP numeric enum fields retain their wire values without adding SL/TP placement RPCs. Rust bindings are generated into
Cargo's OUT_DIR using the bundled protoc executable.
