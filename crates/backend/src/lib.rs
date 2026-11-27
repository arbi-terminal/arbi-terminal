pub mod api;
mod assembly;

pub use assembly::{Backend, ShutdownHandle};

mod controllers {
    pub mod ui {
        pub mod ui_controller;
    }
    pub mod asynchronous {
        pub mod market_data_events_controller;
        pub mod trading_events_controller;
    }
    pub mod schedule {
        pub mod schedule_controller;
    }
}

mod core {
    pub mod api {
        pub mod schema {
            pub mod commands;
            pub mod errors;
            pub mod events;
            pub mod queries;
            pub mod results;
        }
        pub mod service;
    }
    pub mod application {
        pub mod ports {
            pub mod account_order_write_repository;
            pub mod api_key_read_repository;
            pub mod api_key_write_repository;
            pub mod cycle_read_repository;
            pub mod cycle_write_repository;
            pub mod setting_read_repository;
            pub mod setting_write_repository;
            pub mod subscription_read_repository;
            pub mod subscription_write_repository;
            pub mod trade_read_repository;
            pub mod trade_write_repository;
            pub mod tradeapi {
                pub mod schema {
                    pub mod commands;
                    pub mod errors;
                    pub mod queries;
                    pub mod result;
                }
                pub mod trade_api_client;
            }
            pub mod event_publisher;
            pub mod si_service_inner_client;
        }

        pub mod service_impl;
    }
    pub mod domain {
        pub mod aggregates {
            pub mod account_order;
            pub mod api_key;
            pub mod cycle;
            pub mod setting;
            pub mod subscription;
            pub mod trade;
        }
    }
    pub mod ports {
        pub mod account_order_read_repository;
        pub mod api_key_inner_read_repository;
        pub mod events_handler;
        pub mod tradeapi {
            pub mod schema {
                pub mod events;
            }
            pub mod market_data_events_handler;
            pub mod trading_events_handler;
        }
        pub mod si_service {
            pub mod schema {
                pub mod commands;
                pub mod errors;
                pub mod events;
                pub mod queries;
                pub mod results;
            }
            pub mod si_service_client;
            pub mod si_service_events_handler;
        }
    }
}

mod infrastructure {
    pub mod account_order_read_repository_impl;
    pub mod account_order_write_repository_impl;
    pub mod api_key_inner_read_repository_impl;
    pub mod api_key_read_repository_impl;
    pub mod api_key_write_repository_impl;
    pub mod cycle_read_repository_impl;
    pub mod cycle_write_repository_impl;
    pub mod db_impl;
    pub mod events_pub_sub_impl;
    mod key_store_impl;
    pub mod setting_read_repository_impl;
    pub mod setting_write_repository_impl;
    pub mod tradeapi {
        mod market_data_impl;
        mod trade_api_mapping;
        mod trading_impl;

        mod proto {
            pub mod google {
                pub mod r#type {
                    tonic::include_proto!("google.r#type");
                }
            }

            pub mod grpc {
                pub mod tradeapi {
                    pub mod v1 {
                        tonic::include_proto!("grpc.tradeapi.v1");
                        pub mod orders {
                            tonic::include_proto!("grpc.tradeapi.v1.orders");
                        }
                        pub mod accounts {
                            tonic::include_proto!("grpc.tradeapi.v1.accounts");
                        }
                        pub mod assets {
                            tonic::include_proto!("grpc.tradeapi.v1.assets");
                        }
                        pub mod auth {
                            tonic::include_proto!("grpc.tradeapi.v1.auth");
                        }
                        pub mod marketdata {
                            tonic::include_proto!("grpc.tradeapi.v1.marketdata");
                        }
                    }
                }
            }
        }
        pub mod trade_api_impl;
    }
    pub mod si_service {
        pub mod si_service_impl;
    }
    pub mod subscription_read_repository_impl;
    pub mod subscription_write_repository_impl;
    pub mod trade_read_repository_impl;
    pub mod trade_write_repository_impl;
}

mod shared {
    pub mod ast;
    pub mod common;
    pub mod config;
    lalrpop_util::lalrpop_mod!(pub grammar, "/shared/grammar.rs");
    pub mod lexer;
    pub mod tokens;
}
