pub mod astar;
pub mod bench;
pub mod dijkstra;
pub mod extensions;
pub mod grid;
pub mod heading;
pub mod math;
pub mod nom;
pub mod program;
pub mod union_find;

#[macro_export]
macro_rules! read_input {
    () => {{
        static INPUT: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))
                .expect("Failed to read input.txt")
        });
        INPUT.as_str()
    }};
}

#[macro_export]
macro_rules! answer {
    ($func:ident($($args:expr),*)) => {{
        let start = std::time::Instant::now();
        let result = $func($($args),*);
        let elapsed = start.elapsed();
        println!("[{:>6.2?}] {}: {}", elapsed, stringify!($func), result);
        result
    }};
    ($expr:expr) => {{
        let result = $expr;
        println!("{}", result);
        result
    }};
}

/// Generates `fn main` for a day: reads input.txt, parses it, then runs and times both parts.
///
/// Run with `--bench` (`cargo run --release -- --bench`) to instead call the parser and each
/// part many times in-process and report the fastest and median time of each; see [`bench::run`].
#[macro_export]
macro_rules! main {
    ($parse:path, $($problem:ident),+ $(,)?) => {
        fn main() {
            let raw = $crate::read_input!();
            if $crate::bench::requested() {
                $crate::bench::run("parse", || $parse(std::hint::black_box(raw)));
                let input = $parse(raw);
                $(
                    $crate::bench::run(stringify!($problem), || $problem(std::hint::black_box(&input)));
                )+
                return;
            }
            let input = $parse(raw);
            $(
                let _ = $crate::answer!($problem(&input));
            )+
        }
    };
}

pub fn to_number(value: &[u32]) -> u32 {
    value.iter().fold(0, |acc, x| (acc * 10) + x)
}

pub fn digits(input: usize) -> Vec<u8> {
    let mut input = input;
    let mut v = vec![];

    if input == 0 {
        return vec![0];
    }

    while input != 0 {
        let digit = input % 10;
        input /= 10;

        v.push(digit as u8);
    }

    v.reverse();
    v
}

pub fn transpose<T: Clone + Copy>(input: &[Vec<T>]) -> Vec<Vec<T>> {
    let width = input[0].len();
    // transpose the nested vec so we can examine each char index
    let mut i_t: Vec<Vec<T>> = vec![vec![]; width];
    (0..width).for_each(|x| {
        (0..input.len()).for_each(|y| i_t[x].push(input[y][x]));
    });

    i_t
}
