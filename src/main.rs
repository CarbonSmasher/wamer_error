use wasmer::Store;
use wasmer_compiler_singlepass::Singlepass;

fn main() {
    let store = Store::new(Singlepass::new());
}
