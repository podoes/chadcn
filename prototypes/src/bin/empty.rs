#![allow(dead_code, unsafe_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
struct Count;
static N: AtomicUsize = AtomicUsize::new(0);
// SAFETY: forwards every call to the system allocator unchanged.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { N.fetch_add(1, Relaxed); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
}
#[global_allocator]
static A: Count = Count;
fn page(out: &mut String, app: &str, _e: Option<&str>) { maud::Render::render_to(&app, out) }
fn main() {
    let app = std::env::args().next().unwrap_or_default();
    let error = (app.len() > 1).then_some("Not an address.");
    let mut out = String::with_capacity(8192);
    let before = N.load(Relaxed);
    page(&mut out, &app, error);
    let allocs = N.load(Relaxed) - before;
    let bytes = out.len();
    let mut best = u128::MAX;
    for _ in 0..7 {
        let start = std::time::Instant::now();
        for _ in 0..20_000 { out.clear(); page(&mut out, std::hint::black_box(&app), std::hint::black_box(error)); std::hint::black_box(&out); }
        best = best.min(start.elapsed().as_nanos() / 20_000);
    }
    println!("empty: {best} ns/page, {allocs} allocations, {bytes} bytes of HTML");
}
