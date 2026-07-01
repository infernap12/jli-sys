fn main() {
	println!("cargo:rerun-if-changed=build.rs");

	// Note: linkage is declared in `src/bindings.rs` via
	// `#[link(name = "jli", kind = "raw-dylib")]`, injected during regeneration
	// below. cargo's `rustc-link-lib` directive doesn't accept the raw-dylib
	// kind, so it can't live here. raw-dylib means the linker synthesizes the
	// import stubs from the `extern` declarations: no `jli.lib` import library
	// is needed (the JDK no longer ships one), only `jli.dll` at runtime.

	// `src/bindings.rs` is committed to the repo, so ordinary builds need no
	// libclang/bindgen. Enable the `regenerate` feature to refresh it.
	#[cfg(feature = "regenerate")]
	regenerate_bindings();
}

#[cfg(feature = "regenerate")]
fn regenerate_bindings() {
	use std::env;
	use std::fs;
	use std::path::PathBuf;

	const HEADER: &str = "jli_util.h";

	let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
	println!("cargo:rerun-if-changed={HEADER}");

	let bindings = bindgen::Builder::default()
		.header(HEADER)
		// let clang resolve `#include <jni.h>` from the crate root
		.clang_arg(format!("-I{manifest_dir}"))
		.allowlist_file("jli_util.h")
		// collapse into a single extern block so one #[link] covers everything
		.merge_extern_blocks(true)
		// regenerate if any included header changes
		.parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
		.generate()
		.expect("unable to generate bindings");

	// Attach the raw-dylib link attribute in source.
	let code = bindings.to_string().replace(
		"unsafe extern \"C\" {",
		"#[link(name = \"jli\", kind = \"raw-dylib\")]\nunsafe extern \"C\" {",
	);

	let out_path = PathBuf::from(manifest_dir).join("src").join("bindings.rs");
	fs::write(&out_path, code).expect("couldn't write bindings");
}