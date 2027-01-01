cfg_select! {
    any(feature = "f1", feature = "f4") => {
        mod v1_v2;
        pub use v1_v2::*;
    }
    _ => {}
}
