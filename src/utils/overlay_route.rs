use gpx::read;
use image::{GenericImageView, Rgba};
use imageproc::drawing::draw_line_segment_mut;
use std::fs::File;

pub fn overlay_route() {
  // Load background image
  let bg = image::open("source/image.jpg").expect("Failed to open background image");

  // Convert background to RgbaImage
  let mut img = bg.to_rgba8();

  let (width, height) = bg.dimensions();

  println!("{} {}", width, height);

  // Offset where route will be drawn (top-left corner)
  let offset_x = (width as f32) * 0.05;
  let offset_y = (height as f32) * 0.87;

  // Desired route size
  let route_width = 400.0_f32;
  let route_height = 400.0_f32;

  // Open GPX file
  let file = File::open("source/run.gpx").expect("Failed to open GPX file");
  let gpx = read(file).expect("Failed to read GPX file");

  // Collect all points as (lat, lon)
  let mut points = Vec::new();
  for track in gpx.tracks {
    for segment in track.segments {
      for point in segment.points {
        let p = point.point();
        points.push((p.y() as f32, p.x() as f32));
      }
    }
  }

  if points.is_empty() {
    println!("No points in GPX file!");
    return;
  }

  // Find bounding box of lat/lon
  let min_lat = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
  let max_lat = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
  let min_lon = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
  let max_lon = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);

  // Convert lat/lon to image coordinates scaled to 200x200 and offset to top-left
  let route: Vec<(f32, f32)> = points
    .iter()
    .map(|&(lat, lon)| {
      let x = offset_x + (lon - min_lon) / (max_lon - min_lon) * route_width;
      let y = offset_y + route_height - ((lat - min_lat) / (max_lat - min_lat) * route_height);
      (x, y)
    })
    .collect();

  // Draw thick white route
  let thickness = 5;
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

  // Save result
  img
    .save("outputs/route_on_bg_small.png")
    .expect("Failed to save image");
  println!("Route drawn on background image at top-left corner with size 200x200");
}
