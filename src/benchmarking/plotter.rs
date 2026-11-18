use crate::benchmarking::functions::BenchmarkMetrics;
use crate::config::config;
use crate::config::models::ExportConfig;
use plotters::coord::Shift;
use plotters::coord::types::RangedCoordf64;
use plotters::prelude::*;
use std::error::Error;
use std::io::{Error as IoError, ErrorKind};

const FFD_COLOR: RGBColor = RGBColor(31, 119, 180);
const GGA_COLOR: RGBColor = RGBColor(255, 127, 14);
const IMAGE_SIZE: (u32, u32) = (2400, 1500);

macro_rules! chart {
    ($root:expr,$title:expr) => {
        ChartBuilder::on($root)
            .caption(
                $title,
                ("sans-serif", 36).into_font().style(FontStyle::Bold),
            )
            .margin(45)
            .x_label_area_size(75)
            .y_label_area_size(90)
    };
}

fn root(path: &String) -> Result<DrawingArea<BitMapBackend<'_>, Shift>, Box<dyn Error>> {
    let root = BitMapBackend::new(path, IMAGE_SIZE).into_drawing_area();
    root.fill(&WHITE)?;
    Ok(root)
}

fn get_export_config(key: &'static str) -> Result<&'static ExportConfig, Box<dyn Error>> {
    Ok(config().export.get(key).ok_or_else(|| {
        IoError::new(
            ErrorKind::NotFound,
            format!("{key} export configuration is missing"),
        )
    })?)
}

pub struct Plotter {
    source: Vec<BenchmarkMetrics>,
    input_sizes: Vec<usize>,
}

impl Plotter {
    pub fn from_source(source: Vec<BenchmarkMetrics>) -> Self {
        Self {
            input_sizes: source.iter().map(|metrics| metrics.input_size).collect(),
            source,
        }
    }

    pub fn plot_occupation_ratio_graph(&self) -> Result<(), Box<dyn Error>> {
        let export = get_export_config("occupation_ratio")?;
        let root = root(&export.path)?;

        let x_range = self.x_range()?;
        let mut chart = chart!(&root, &export.title).build_cartesian_2d(x_range, 0.0..100.0f64)?;

        chart
            .configure_mesh()
            .x_desc(&export.xlabel)
            .y_desc(&export.ylabel)
            .axis_desc_style(("sans-serif", 28))
            .label_style(("sans-serif", 22))
            .light_line_style(WHITE)
            .draw()?;

        let ffd = self.means(|metrics| {
            metrics
                .ffd_results
                .iter()
                .map(|result| (result.avg_occupation_ratio * 100.0) as f64)
                .collect()
        });
        let gga = self.means(|metrics| {
            metrics
                .gga_results
                .iter()
                .map(|result| (result.avg_occupation_ratio * 100.0) as f64)
                .collect()
        });

        draw_line_series(
            &mut chart,
            &self.input_sizes,
            &ffd,
            FFD_COLOR,
            "FFD-3D",
            false,
        )?;
        draw_line_series(&mut chart, &self.input_sizes, &gga, GGA_COLOR, "GGA", true)?;
        chart
            .configure_series_labels()
            .position(SeriesLabelPosition::LowerRight)
            .background_style(WHITE.mix(0.9))
            .border_style(BLACK)
            .label_font(("sans-serif", 22))
            .draw()?;
        root.present()?;
        Ok(())
    }

    pub fn plot_execution_times_graph(&self) -> Result<(), Box<dyn Error>> {
        let export = get_export_config("execution_times")?;
        let root = root(&export.path)?;

        let ffd = self.means(|metrics| {
            metrics
                .ffd_results
                .iter()
                .map(|result| result.execution_time.as_secs_f64() * 1000.0)
                .collect()
        });
        let gga = self.means(|metrics| {
            metrics
                .gga_results
                .iter()
                .map(|result| result.execution_time.as_secs_f64() * 1000.0)
                .collect()
        });
        let max_value = ffd.iter().chain(gga.iter()).copied().fold(0.0, f64::max);

        let min_value = ffd.iter().chain(gga.iter()).copied().fold(0.0, f64::min);

        let mut chart = chart!(&root, &export.title).build_cartesian_2d(
            -0.5..self.input_sizes.len() as f64 - 0.5,
            (min_value..max_value * 1.5).log_scale(),
        )?;

        let labels = self
            .input_sizes
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        chart
            .configure_mesh()
            .x_desc(&export.xlabel)
            .y_desc(&export.ylabel)
            .x_labels(labels.len())
            .x_label_formatter(&|x| labels.get(x.round() as usize).cloned().unwrap_or_default())
            .axis_desc_style(("sans-serif", 28))
            .label_style(("sans-serif", 22))
            .draw()?;

        draw_bars(&mut chart, &ffd, FFD_COLOR, "FFD-3D", 0.36, 1, min_value)?;
        draw_bars(&mut chart, &gga, GGA_COLOR, "GGA", 0.36, 0, min_value)?;
        chart
            .configure_series_labels()
            .background_style(WHITE.mix(0.9))
            .border_style(BLACK)
            .label_font(("sans-serif", 22))
            .draw()?;
        root.present()?;
        Ok(())
    }

    pub fn plot_parcel_count_graph(&self) -> Result<(), Box<dyn Error>> {
        let export = get_export_config("parcel_count")?;
        let root = root(&export.path)?;

        let x_range = self.x_range()?;
        let ffd = self.means(|metrics| {
            metrics
                .ffd_results
                .iter()
                .map(|result| result.num_parcels as f64)
                .collect()
        });
        let gga = self.means(|metrics| {
            metrics
                .gga_results
                .iter()
                .map(|result| result.num_parcels as f64)
                .collect()
        });
        let max_value = ffd
            .iter()
            .chain(gga.iter())
            .copied()
            .fold(0.0, f64::max)
            .max(1.0);

        let mut chart =
            chart!(&root, &export.title).build_cartesian_2d(x_range, 0.0..max_value * 1.15)?;
        chart
            .configure_mesh()
            .x_desc(&export.xlabel)
            .y_desc(&export.ylabel)
            .axis_desc_style(("sans-serif", 28))
            .label_style(("sans-serif", 22))
            .draw()?;

        draw_line_series(
            &mut chart,
            &self.input_sizes,
            &ffd,
            FFD_COLOR,
            "FFD-3D",
            false,
        )?;
        draw_line_series(&mut chart, &self.input_sizes, &gga, GGA_COLOR, "GGA", true)?;
        chart
            .configure_series_labels()
            .position(SeriesLabelPosition::LowerRight)
            .background_style(WHITE.mix(0.9))
            .border_style(BLACK)
            .label_font(("sans-serif", 22))
            .draw()?;
        root.present()?;
        Ok(())
    }

    fn x_range(&self) -> Result<std::ops::Range<f64>, Box<dyn Error>> {
        let (first, last) = match (self.input_sizes.first(), self.input_sizes.last()) {
            (Some(first), Some(last)) => (*first as f64, *last as f64),
            _ => {
                return Err(IoError::new(
                    ErrorKind::InvalidInput,
                    "cannot plot empty benchmark data",
                )
                .into());
            }
        };
        let padding = ((last - first) * 0.05).max(1.0);
        Ok((first - padding)..(last + padding))
    }

    fn means<F>(&self, values: F) -> Vec<f64>
    where
        F: Fn(&BenchmarkMetrics) -> Vec<f64>,
    {
        self.source
            .iter()
            .map(|metrics| {
                let values = values(metrics);
                if values.is_empty() {
                    0.0
                } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            })
            .collect()
    }
}

fn draw_line_series<DB: DrawingBackend>(
    chart: &mut ChartContext<'_, DB, Cartesian2d<RangedCoordf64, RangedCoordf64>>,
    x: &[usize],
    y: &[f64],
    color: RGBColor,
    label: &str,
    square_marker: bool,
) -> Result<(), DrawingAreaErrorKind<DB::ErrorType>> {
    let points = x.iter().zip(y).map(|(&x, &y)| (x as f64, y));
    chart
        .draw_series(LineSeries::new(points.clone(), color.stroke_width(4)))?
        .label(label)
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 30, y)], color.stroke_width(4)));
    if square_marker {
        chart.draw_series(PointSeries::of_element(
            points,
            10,
            color.filled(),
            &|coordinate, size, style| {
                EmptyElement::at(coordinate) + Rectangle::new([(-size, -size), (size, size)], style)
            },
        ))?;
    } else {
        chart.draw_series(PointSeries::of_element(
            points,
            10,
            color.filled(),
            &|coordinate, size, style| {
                EmptyElement::at(coordinate) + Circle::new((0, 0), size, style)
            },
        ))?;
    }
    Ok(())
}

fn draw_bars<DB: DrawingBackend>(
    chart: &mut ChartContext<'_, DB, Cartesian2d<RangedCoordf64, LogCoord<f64>>>,
    values: &[f64],
    color: RGBColor,
    label: &str,
    width: f64,
    offset: i32,
    bottom: f64,
) -> Result<(), DrawingAreaErrorKind<DB::ErrorType>> {
    let offset = offset as f64 * width;
    chart
        .draw_series(values.iter().enumerate().map(|(index, &value)| {
            Rectangle::new(
                [
                    (index as f64 - width + offset, bottom),
                    (index as f64 + offset, value),
                ],
                color.filled(),
            )
        }))?
        .label(label)
        .legend(move |(x, y)| Rectangle::new([(x, y - 8), (x + 20, y + 8)], color.filled()));
    chart.draw_series(values.iter().enumerate().map(|(index, value)| {
        Text::new(
            format!("{value:.3}"),
            (index as f64 - width / 2.0 + offset, value * 1.15),
            ("sans-serif", 20).into_font(),
        )
    }))?;
    Ok(())
}
