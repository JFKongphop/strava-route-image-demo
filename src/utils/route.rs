use gpx::read;
use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_line_segment_mut;
use std::fs::File;

#[allow(deprecated)]
pub fn route() {
  // Open GPX file
  let file = File::open("source/run.gpx").expect("Failed to open GPX file");
  let gpx = read(file).expect("Failed to read GPX file");

  // Collect all points as (lat, lon)
  let mut points = Vec::new();
  for track in gpx.tracks {
    for segment in track.segments {
      for point in segment.points {
        let p = point.point();
        points.push((p.lat() as f32, p.lng() as f32)); // convert to f32
      }
    }
  }

  if points.is_empty() {
    println!("No points in GPX file!");
    return;
  }

  // Image size
  let img_width = 800.0_f32;
  let img_height = 800.0_f32;

  // Margin around route
  let margin = 20.0_f32;

  // Find bounding box of lat/lon
  let min_lat = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
  let max_lat = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
  let min_lon = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
  let max_lon = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);

  // Convert lat/lon to image coordinates with margin
  let route: Vec<(f32, f32)> = points
    .iter()
    .map(|&(lat, lon)| {
      let x = margin + (lon - min_lon) / (max_lon - min_lon) * (img_width - 2.0 * margin);
      // Flip y after scaling, then add top margin
      let y = margin + (img_height - 2.0 * margin)
        - ((lat - min_lat) / (max_lat - min_lat) * (img_height - 2.0 * margin));
      (x, y)
    })
    .collect();

  // Create image background
  let mut img = RgbaImage::from_pixel(img_width as u32, img_height as u32, Rgba([0, 0, 0, 0]));

  // Draw thick route line
  let thickness = 10; // pixels
  for w in route.windows(2) {
    let (x1, y1) = w[0];
    let (x2, y2) = w[1];

    for dx in -(thickness / 2)..=(thickness / 2) {
      for dy in -(thickness / 2)..=(thickness / 2) {
        draw_line_segment_mut(
          &mut img,
          (x1 + dx as f32, y1 + dy as f32),
          (x2 + dx as f32, y2 + dy as f32),
          Rgba([255, 255, 255, 255]),
        );
      }
    }
  }

  // Save image
  img.save("outputs/route.png").expect("Failed to save image");
  println!("Route saved to route.png with margin and thick lines");
}
