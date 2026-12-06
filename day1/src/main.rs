use std::hint::unreachable_unchecked;

#[cfg(debug_assertions)]
const fn get_file() -> &'static str {
    include_str!("../input2.txt")
}

#[cfg(not(debug_assertions))]
const fn get_file() -> &'static str {
    include_str!("../input.txt")
}

fn main() {
    const FILE: &str = get_file();
    println!("Part 1: {}", part_1(FILE));
    // println!("Part 2: {}", part_2(FILE));
}

fn part_1(file: &str) -> usize {
    todo!()
}

fn part_2(file: &str) -> usize {
    todo!()
}

mod test {

    #[test]
    fn right_exact() {
        const FILE: &str = r#"R50"#;

        let res = super::part_2(FILE);
        assert_eq!(res, 1);
    }

    #[test]
    fn left_exact() {
        const FILE: &str = r#"L50"#;

        let res = super::part_2(FILE);
        assert_eq!(res, 1);
    }

    #[test]
    fn left_over() {
        const FILE: &str = r#"L99"#;
        let res = super::part_2(FILE);
        assert_eq!(res, 1);
    }

    #[test]
    fn right_over() {
        const FILE: &str = r#"R99"#;
        let res = super::part_2(FILE);
        assert_eq!(res, 1);
    }

    #[test]
    fn left_over_exact() {
        const FILE: &str = r#"L150"#;
        let res = super::part_2(FILE);
        assert_eq!(res, 2);
    }

    #[test]
    fn right_over_exact() {
        const FILE: &str = r#"R150"#;
        let res = super::part_2(FILE);
        assert_eq!(res, 2);
    }
}
