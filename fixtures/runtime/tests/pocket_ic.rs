//! PocketIC runtime fixture for the Stable64 v1 acceptance driver.
//!
//! Requires the runtime canister wasm:
//! `cargo build -p verus-ic-runtime-canister --target wasm32-unknown-unknown --release`.
//! Override the location with `VERUS_IC_RUNTIME_WASM`.

use std::path::PathBuf;

use candid::Encode;
use pocket_ic::{query_candid, update_candid, PocketIcBuilder};

fn wasm_bytes() -> Vec<u8> {
    let path = std::env::var_os("VERUS_IC_RUNTIME_WASM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/wasm32-unknown-unknown/release/verus_ic_runtime_canister.wasm")
        });
    std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "read {}: {e}; build the runtime canister for wasm first (plan 0002 step 6)",
            path.display()
        )
    })
}

#[test]
fn roundtrip_growth_and_upgrade_keep_stable_memory() {
    let wasm = wasm_bytes();
    let pic = PocketIcBuilder::new()
        .with_server_binary(env!("POCKET_IC_BIN").into())
        .with_application_subnet()
        .build();

    let canister = pic.create_canister();
    pic.add_cycles(canister, 2_000_000_000_000);
    pic.install_canister(canister, wasm.clone(), Encode!().unwrap(), None);

    let (echo,): (Vec<u8>,) =
        update_candid(&pic, canister, "roundtrip", (vec![1u8, 2, 3, 4],)).expect("roundtrip");
    assert_eq!(echo, vec![1, 2, 3, 4]);

    let (pages,): (u64,) = query_candid(&pic, canister, "pages", ()).expect("pages");
    assert!(pages >= 1, "driver must grow empty memory, got {pages}");

    let (read_back,): (Vec<u8>,) =
        update_candid(&pic, canister, "read_at", (0u64, 4u64)).expect("read_at");
    assert_eq!(read_back, vec![1, 2, 3, 4]);

    update_candid::<_, ()>(&pic, canister, "grow_to", (2u64,)).expect("grow_to");
    let (pages,): (u64,) = query_candid(&pic, canister, "pages", ()).expect("pages after grow");
    assert_eq!(pages, 2);

    pic.upgrade_canister(canister, wasm, Encode!().unwrap(), None)
        .expect("upgrade with the same image");

    let (pages,): (u64,) = query_candid(&pic, canister, "pages", ()).expect("pages after upgrade");
    assert_eq!(pages, 2, "stable memory must persist across an upgrade");
    let (read_back,): (Vec<u8>,) =
        update_candid(&pic, canister, "read_at", (0u64, 4u64)).expect("read_at after upgrade");
    assert_eq!(
        read_back,
        vec![1, 2, 3, 4],
        "written bytes must persist across an upgrade"
    );

    let (echo,): (Vec<u8>,) = update_candid(&pic, canister, "roundtrip", (vec![9u8, 8, 7, 6],))
        .expect("roundtrip after upgrade");
    assert_eq!(echo, vec![9, 8, 7, 6]);
}
