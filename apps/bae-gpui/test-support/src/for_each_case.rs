/// One test of `$check` for each case, in a module of the check's name, so that the runner
/// runs, times and names each case on its own. A `gpui` check also takes the test's app
/// context. The calling module has the `$check` function, which takes a case's value.
#[macro_export]
macro_rules! for_each_case {
    (gpui $check:ident: $($case:ident => $value:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[gpui::test]
                fn $case(cx: &mut gpui::TestAppContext) {
                    super::$check($value, cx);
                }
            )+
        }
    };
    ($check:ident: $($case:ident => $value:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[test]
                fn $case() {
                    super::$check($value);
                }
            )+
        }
    };
}
