//! Os dias da semana em que um alarme toca: 0 = domingo … 6 = sábado.
//! Lista vazia = toca uma vez só.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_sets() {
        assert_eq!(format_days(&[]), "uma vez");
        assert_eq!(format_days(&[0, 1, 2, 3, 4, 5, 6]), "todos os dias");
        assert_eq!(format_days(&[1, 2, 3, 4, 5]), "dias úteis");
        assert_eq!(format_days(&[0, 6]), "fins de semana");
    }

    #[test]
    fn other_sets_list_short_names_from_sunday() {
        assert_eq!(format_days(&[1, 3, 5]), "seg, qua, sex");
        assert_eq!(format_days(&[0, 1]), "dom, seg");
        assert_eq!(format_days(&[6]), "sáb");
        assert_eq!(format_days(&[2, 4]), "ter, qui");
        assert_eq!(format_days(&[1, 2, 3, 4, 5, 6]), "seg, ter, qua, qui, sex, sáb");
    }

    #[test]
    fn order_and_repeats_do_not_matter() {
        assert_eq!(format_days(&[5, 1, 3, 3]), "seg, qua, sex");
        assert_eq!(format_days(&[6, 0, 6]), "fins de semana");
    }

    #[test]
    fn invalid_days_are_ignored() {
        assert_eq!(format_days(&[7, 200]), "uma vez");
        assert_eq!(normalize_days(&[5, 1, 9, 3, 3]), vec![1, 3, 5]);
        assert_eq!(normalize_days(&[]), Vec::<u8>::new());
    }
}

pub const SHORT_NAMES: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];

/// Só dias válidos, sem repetição, em ordem a partir do domingo.
pub fn normalize_days(days: &[u8]) -> Vec<u8> {
    let mut days: Vec<u8> = days.iter().copied().filter(|d| *d <= 6).collect();
    days.sort_unstable();
    days.dedup();
    days
}

/// O resumo que a lista mostra embaixo da hora: "dias úteis",
/// "todos os dias", "seg, qua, sex", "uma vez".
pub fn format_days(days: &[u8]) -> String {
    let days = normalize_days(days);
    let named = match days.as_slice() {
        [] => Some("uma vez"),
        [0, 1, 2, 3, 4, 5, 6] => Some("todos os dias"),
        [1, 2, 3, 4, 5] => Some("dias úteis"),
        [0, 6] => Some("fins de semana"),
        _ => None,
    };
    named.map(str::to_string).unwrap_or_else(|| list_short_names(&days))
}

fn list_short_names(days: &[u8]) -> String {
    days.iter().map(|d| SHORT_NAMES[usize::from(*d)]).collect::<Vec<_>>().join(", ")
}
