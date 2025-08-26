use polars::prelude::*;
use std::fs::File;

pub fn csv_data() -> PolarsResult<()> {
  let file = File::open("source/run.csv").expect("cannot open file");
  let lf = CsvReader::new(file)
    .finish()
    .expect("failed to create CsvReader");

  println!("{:?}", lf);

  let last_row = lf.tail(Some(1));

  let avg_pace_series = last_row.column("Avg Pace")?;
  let avg_pace_val = avg_pace_series.str()?.get(0).unwrap();

  // Extract "GetDistance" as f64
  let distance_series = last_row.column("GetDistance")?;
  let distance_val = distance_series.f64()?.get(0).unwrap();

  println!("Avg Pace: {}", avg_pace_val);
  println!("Distance: {}", distance_val);

  Ok(())
}
