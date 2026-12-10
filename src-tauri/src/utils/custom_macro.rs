/// Join path segments. Every segment after the first is treated as relative: a leading
/// `/` or `\` (or a Windows drive prefix) is dropped, so it can't replace the path built so far.
#[macro_export]
macro_rules! join_path {
  ($first:expr $(, $seg:expr)* $(,)?) => {{
        #[allow(unused_mut)]
        let mut path = std::path::PathBuf::from($first);
        $(
            path.extend(std::path::Path::new($seg).components().filter(|c| {
                !matches!(
                    c,
                    std::path::Component::RootDir | std::path::Component::Prefix(_)
                )
            }));
        )*
        path
    }};
}

#[macro_export]
macro_rules! resolve_existing_path {
    ($($seg:expr),+ $(,)?) => {{
        let joined_path = $crate::join_path!($($seg),+);
        joined_path.exists().then_some(joined_path)
    }};
}

#[macro_export]
macro_rules! pathbuf_to_string {
    ($pathbuf:expr) => {
        ($pathbuf).to_string_lossy().into_owned()
    };
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    #[test]
    fn join_path_treats_later_segments_as_relative() {
        let base = PathBuf::from("base");
        assert_eq!(
            crate::join_path!(&base, "/The Creative Assembly/Warhammer3/", "x.save"),
            PathBuf::from("base")
                .join("The Creative Assembly")
                .join("Warhammer3")
                .join("x.save")
        );
        assert_eq!(
            crate::join_path!(&base, "data/"),
            PathBuf::from("base").join("data")
        );
    }

    #[cfg(windows)]
    #[test]
    fn join_path_keeps_the_drive_on_windows() {
        assert_eq!(
            crate::join_path!(
                r"C:\Users\x\AppData\Roaming",
                r"\The Creative Assembly\Warhammer3"
            ),
            PathBuf::from(r"C:\Users\x\AppData\Roaming\The Creative Assembly\Warhammer3")
        );
    }
}
