fn main() {
    println!("cargo:rerun-if-changed=proto/stream.proto");
    prost_build::Config::new()
        .out_dir("src/generated")
        .compile_protos(&["proto/stream.proto"], &["proto"])
        .unwrap();
}