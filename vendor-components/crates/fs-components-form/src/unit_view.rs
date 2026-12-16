//! [`unit_view!`](crate::unit_view): the view type of a component that keeps nothing of its own.
//!
//! Pattern: Abstract Factory – the macro declares the factory object named after its widget (the root [`FormView`](crate::form_view::FormView));
//! what it makes (`mount` of the toolkit extension) stays in the component. A view with state of its own writes its type itself.

/// Declares a field-less `pub struct` and its [`FormView`](crate::form_view::FormView), whose `widget` is `$widget`.
///
/// ```
/// pub const WIDGET: &str = "Grid";
///
/// fs_components_form::unit_view! {
///     /// The view of the block `grid`.
///     View => WIDGET
/// }
/// ```
#[macro_export]
macro_rules! unit_view {
    ($(#[$meta:meta])* $view:ident => $widget:expr) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $view;

        impl $crate::form_view::FormView for $view {
            fn widget(&self) -> &'static str {
                $widget
            }
        }
    };
}
