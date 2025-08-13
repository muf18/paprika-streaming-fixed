// This exposes the prost-generated code for package `paprika.stream`.
// build.rs compiles proto/proto/stream.proto into $OUT_DIR/paprika.stream.rs
pub mod paprika {
    pub mod stream {
        include!(concat!(env!("OUT_DIR"), "/paprika.stream.rs"));
    }
}
