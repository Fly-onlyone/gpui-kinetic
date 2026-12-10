//! A figure that counts up from zero.

/// A figure such as `286`, `62.5%` or `1,204 lines`, `progress` of the way
/// up from zero. Text that does not start with a number is returned as it is.
pub fn count_up(value: &str, progress: f32) -> String {
    let digits = value
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(value.len());
    let (figure, rest) = value.split_at(digits);
    let plain: String = figure.chars().filter(|c| *c != ',').collect();
    let Ok(target) = plain.parse::<f64>() else {
        return value.to_string();
    };
    if progress >= 1.0 {
        return value.to_string();
    }
    let decimals = plain
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    // A spring may dip below zero or pass its target; a count does neither.
    let shown = target * f64::from(progress.clamp(0.0, 1.0));
    format!("{shown:.decimals$}{rest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_counts_up_to_itself() {
        assert_eq!(count_up("286", 0.0), "0");
        assert_eq!(count_up("286", 0.5), "143");
        assert_eq!(count_up("286", 1.0), "286");
    }

    #[test]
    fn decimals_and_what_follows_the_number_are_kept() {
        assert_eq!(count_up("62.5%", 0.5), "31.2%");
        assert_eq!(count_up("62.5%", 1.0), "62.5%");
        assert_eq!(count_up("40 lines", 0.25), "10 lines");
    }

    #[test]
    fn the_finished_figure_is_the_text_it_was_given() {
        assert_eq!(count_up("1,204", 1.0), "1,204");
        assert_eq!(count_up("1,204", 0.5), "602");
    }

    #[test]
    fn an_overshooting_spring_does_not_show_more_than_the_figure() {
        assert_eq!(count_up("10", 1.2), "10");
        assert_eq!(count_up("10", -0.3), "0");
    }

    #[test]
    fn text_that_is_not_a_figure_does_not_count() {
        for word in ["medium", "rust", "—", "", "v2"] {
            assert_eq!(count_up(word, 0.3), word);
        }
    }
}
