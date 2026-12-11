extern crate self as tauri;

pub mod image {
  pub struct Image(pub &'static [u8]);

  impl Image {
    pub const fn new(rgba: &'static [u8], _: u32, _: u32) -> Self {
      Self(rgba)
    }
  }
}

fn main() {
  let icon = tauri_macros::include_image!("../.icons/32x32.png");
  println!("embedded icon: {} bytes", icon.0.len());
  assert_eq!(icon.0.len(), 32 * 32 * 4);
}
