//! Reading direction provider and hook wrapping `monoxus::foundation::shared`.

use dioxus::prelude::*;

pub use monoxus::foundation::shared::Direction;

#[must_use]
const fn resolve_provider_direction(
    dir: Option<Direction>,
    direction: Option<Direction>,
) -> Direction {
    if let Some(d) = direction {
        d
    } else if let Some(d) = dir {
        d
    } else {
        Direction::Ltr
    }
}

/// Properties for [`DirectionProvider`].
#[derive(Clone, PartialEq, Props)]
pub struct DirectionProviderProps {
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub direction: Option<Direction>,
    pub children: Element,
}

/// Provides reading direction (`Ltr` or `Rtl`) context to descendant components.
///
/// Supports both `dir` and `direction` props, with `direction` taking precedence
/// and defaulting to [`Direction::Ltr`].
#[component]
pub fn DirectionProvider(props: DirectionProviderProps) -> Element {
    let resolved = resolve_provider_direction(props.dir, props.direction);

    rsx! {
        monoxus::foundation::shared::DirectionProvider {
            dir: resolved,
            {props.children}
        }
    }
}

/// Reads the active reading direction from the nearest [`DirectionProvider`] or
/// `MonoxusConfig`, falling back to [`Direction::Ltr`] unless `override_dir` is
/// supplied.
#[must_use]
pub fn use_direction(override_dir: Option<Direction>) -> Direction {
    monoxus::foundation::shared::use_direction_context(override_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_provider_direction_precedence() {
        assert_eq!(resolve_provider_direction(None, None), Direction::Ltr);
        assert_eq!(
            resolve_provider_direction(Some(Direction::Rtl), None),
            Direction::Rtl
        );
        assert_eq!(
            resolve_provider_direction(Some(Direction::Ltr), Some(Direction::Rtl)),
            Direction::Rtl
        );
        assert_eq!(
            resolve_provider_direction(Some(Direction::Rtl), Some(Direction::Ltr)),
            Direction::Ltr
        );
    }
}
