#[macro_export]
macro_rules! sorted {
    ($arr:expr) => {{
        let mut arr = $arr;
        arr.sort_unstable();
        arr
    }};
    ($arr:expr; $cb:expr) => {{
        let mut arr = $arr;
        arr.sort_unstable_by($cb);
        arr
    }};
    ($($x:expr),+ $(,)?) => {{
        let mut arr = [$($x),+];
        arr.sort_unstable();
        arr
    }};
    ($($x:expr),+ $(,)?; $cb:expr) => {{
        let mut arr = [$($x),+];
        arr.sort_unstable_by($cb);
        arr
    }}
}