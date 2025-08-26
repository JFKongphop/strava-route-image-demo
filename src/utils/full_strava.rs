use gpx::read;
use image::{GenericImageView, Rgba, RgbaImage};
use imageproc::drawing::draw_line_segment_mut;
use opencv::{core, imgcodecs, imgproc, prelude::*};
use polars::prelude::*;
use std::fs::File;

fn rgba_to_mat(img: &RgbaImage) -> core::Mat {
  let (width, height) = img.dimensions();
  let mut mat = core::Mat::new_rows_cols_with_default(
    height as i32,
    width as i32,
    core::CV_8UC4,
    core::Scalar::all(0.0),
  )
  .unwrap();

  for y in 0..height {
    for x in 0..width {
      let px = img.get_pixel(x, y);
      *mat.at_2d_mut::<core::Vec4b>(y as i32, x as i32).unwrap() =
        core::Vec4b::from([px[0], px[1], px[2], px[3]]);
    }
  }

  mat
}

fn put_text(image: &mut Mat, data: &str, x: i32, y: i32) {
  let white_color  = core::Scalar::new(255.0, 255.0, 255.0, 0.0);
  imgproc::put_text(
    image,
    data,
    core::Point::new(x, y),
    imgproc::FONT_ITALIC,
    3.0,
    white_color,
    12,
    imgproc::LINE_AA,
    false,
  )
  .unwrap();
}

pub fn full_strava() {
  // Load background image
  let bg = image::open("source/image.jpg").expect("Failed to open background image");

  // Convert background to RgbaImage
  let mut img = bg.to_rgba8();
  let (width, height) = bg.dimensions();

  // Offset where route will be drawn (top-left corner)
  let offset_x = (width as f32) * 0.05;
  let offset_y = (height as f32) * 0.80;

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

  // Convert lat/lon to image coordinates
  let route: Vec<(f32, f32)> = points
    .iter()
    .map(|&(lat, lon)| {
      let x = offset_x + (lon - min_lon) / (max_lon - min_lon) * route_width;
      let y = offset_y + route_height - ((lat - min_lat) / (max_lat - min_lat) * route_height);
      (x, y)
    })
    .collect();

  // Draw thick white route
  let thickness = 10;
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

  // Convert RgbaImage to OpenCV Mat
  let mut image = rgba_to_mat(&img);

  // Read CSV with Polars
  let file = File::open("source/run.csv").expect("cannot open file");
  let lf = CsvReader::new(file)
    .finish()
    .expect("failed to create CsvReader");

  let last_row = lf.tail(Some(1));

  let avg_pace_series = last_row.column("Avg Pace").unwrap();
  let avg_pace_val = avg_pace_series.str().unwrap().get(0).unwrap().trim();

  let distance_series = last_row.column("GetDistance").unwrap();
  let distance_val = distance_series.f64().unwrap().get(0).unwrap();

  put_text(
    &mut image, 
    &format!("Pace {}/km", &avg_pace_val[4..]), 
    (width as f32 * 0.55) as i32, 
    (height as f32 * 0.85) as i32
  );


  put_text(
    &mut image, 
    &format!("Distance {:.2} km", distance_val), 
    (width as f32 * 0.55) as i32, 
    (height as f32 * 0.90) as i32
  );

  // // Show preview
  // highgui::imshow("Image Window", &image).unwrap();
  // let _ = highgui::wait_key(0);

  // Save final image once
  imgcodecs::imwrite("outputs/output2.jpg", &image, &core::Vector::new()).unwrap();
  println!("Final image saved to output2.jpg");
}