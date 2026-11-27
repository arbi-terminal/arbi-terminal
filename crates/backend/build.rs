fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-changed=proto");
    println!("cargo:rerun-if-changed=sqlx.toml");

    lalrpop::Configuration::new()
        .emit_rerun_directives(true)
        .process_dir("src")
        .unwrap();

    let mut config = tonic_prost_build::Config::new();
    config.protoc_executable(protoc_bin_vendored::protoc_bin_path().unwrap());
    let includes = [
        std::path::PathBuf::from("proto"),
        protoc_bin_vendored::include_path().unwrap(),
    ];
    tonic_prost_build::configure()
        .compile_with_config(
            config,
            &[
                std::path::PathBuf::from("proto/auth.proto"),
                std::path::PathBuf::from("proto/marketdata.proto"),
                std::path::PathBuf::from("proto/orders.proto"),
                std::path::PathBuf::from("proto/accounts.proto"),
                std::path::PathBuf::from("proto/assets.proto"),
            ],
            &includes,
        )
        .unwrap();
}
