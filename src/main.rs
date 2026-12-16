fn main() {
	// The compile-time target selects the baseline NNUE backend. DotProd is runtime-dispatched per device.
	#[cfg(target_feature = "avx2")]
	println!("Using AVX2 NNUE");
	#[cfg(all(target_arch = "aarch64", not(target_feature = "avx2")))]
	println!("Using ARM64 NEON NNUE");
	#[cfg(all(not(target_arch = "aarch64"), not(target_feature = "avx2")))]
	println!("Using scalar NNUE");
	#[cfg(all(target_arch = "aarch64", feature = "arm-dotprod"))]
	if std::arch::is_aarch64_feature_detected!("dotprod") {
		println!("ARM DotProd available; using SDOT for NNUE layer 1");
	} else {
		println!("ARM DotProd unavailable; using NEON fallback");
	}
	#[cfg(feature = "embed-nnue")]
	println!("Attempting to load embedded nnue...");
	#[cfg(not(feature = "embed-nnue"))]
	println!("Not loading NNUE");

	#[cfg(feature = "nightly")]
	println!("Using `nightly`");

	eeternal_rs::initialize();
	eeternal_rs::uci::run_uci();
}
