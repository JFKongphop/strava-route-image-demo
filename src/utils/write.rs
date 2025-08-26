use opencv::{core::MatTraitConst, highgui, imgcodecs, imgproc};

pub fn write(word: &str) {
  let mut image = match imgcodecs::imread("source/image.jpg", imgcodecs::IMREAD_COLOR) {
    Ok(img) => img,
    Err(e) => {
      println!("Error loading image: {}", e);
      return;
    }
  };

  if image.empty() {
    println!("Error: image is empty.");
    return;
  }

  let width = image.cols() as f32;
  let height = image.rows() as f32;

  if let Err(e) = imgproc::put_text(
    &mut image,
    word,
    opencv::core::Point::new((width * 0.05) as i32, (height * 0.05) as i32),
    imgproc::FONT_ITALIC,
    5.0,
    opencv::core::Scalar::new(255.0, 255.0, 255.0, 0.0),
    12,
    imgproc::LINE_AA,
    false,
  ) {
    println!("Error putting text: {}", e);
  }

  if let Err(e) = highgui::imshow("Image Window", &image) {
    println!("Error showing image: {}", e);
    return;
  }

  let _ = highgui::wait_key(0); // ignore the result
}
