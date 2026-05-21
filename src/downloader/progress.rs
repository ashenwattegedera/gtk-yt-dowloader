#[derive(Clone, Debug)]
pub struct ProgressInfo {
    pub percent: Option<f64>,
    pub speed: Option<String>,
    pub status: String,
}

pub fn parse_progress_line(line: &str) -> ProgressInfo {
    let trimmed = line.trim();

    let percent = parse_percent(trimmed);
    let speed = parse_speed(trimmed);

    ProgressInfo {
        percent,
        speed,
        status: trimmed.to_string(),
    }
}

fn parse_percent(line: &str) -> Option<f64> {
    let percent_index = line.find('%')?;
    let prefix = &line[..percent_index];
    let number = prefix.split_whitespace().last()?;
    number.parse::<f64>().ok()
}

fn parse_speed(line: &str) -> Option<String> {
    let at_index = line.find(" at ")?;
    let rest = &line[at_index + 4..];

    if let Some(eta_index) = rest.find(" ETA") {
        return Some(rest[..eta_index].trim().to_string());
    }

    if let Some(space_index) = rest.find(' ') {
        return Some(rest[..space_index].trim().to_string());
    }

    Some(rest.trim().to_string())
}
