#[cfg(feature = "taffy_tree")]
mod tests {
    use taffy::TaffyTree;
    use taffy::prelude::*;

    #[test]
    fn leaf_respects_explicit_size_constraints_with_an_aspect_ratio() {
        for (size, min_size, max_size, expected) in [
            (
                Size { width: length(80.0), height: auto() },
                Size::AUTO,
                Size { width: auto(), height: length(50.0) },
                (80.0, 50.0),
            ),
            (
                Size { width: auto(), height: length(60.0) },
                Size { width: length(100.0), height: auto() },
                Size::AUTO,
                (100.0, 60.0),
            ),
            (Size { width: length(80.0), height: length(24.0) }, Size::AUTO, Size::AUTO, (80.0, 24.0)),
        ] {
            let mut tree = TaffyTree::<()>::new();
            let child = tree
                .new_leaf(Style { size, min_size, max_size, aspect_ratio: Some(1.0), ..Default::default() })
                .unwrap();
            tree.compute_layout(child, Size::MAX_CONTENT).unwrap();
            let actual = tree.layout(child).unwrap().size;
            assert_eq!((actual.width, actual.height), expected);
        }
    }

    #[test]
    fn leaf_preserves_measured_height_at_a_limited_width() {
        for (box_sizing, expected) in [(BoxSizing::BorderBox, (80.0, 65.0)), (BoxSizing::ContentBox, (90.0, 65.0))] {
            let mut tree = TaffyTree::<()>::new();
            let child = tree
                .new_leaf(Style {
                    aspect_ratio: Some(2.0),
                    max_size: Size { width: length(80.0), height: auto() },
                    padding: Rect { left: length(5.0), right: length(5.0), top: length(5.0), bottom: length(5.0) },
                    box_sizing,
                    ..Default::default()
                })
                .unwrap();
            tree.compute_layout_with_measure(child, Size::MAX_CONTENT, |input, _, _, style| {
                taffy::compute_leaf_layout(input, style, |_, _| 0.0, |_, _| Size { width: 120.0, height: 55.0 })
            })
            .unwrap();
            let actual = tree.layout(child).unwrap().size;
            assert_eq!((actual.width, actual.height), expected, "{box_sizing:?}");
        }
    }

    #[cfg(any(feature = "block_layout", feature = "flexbox", feature = "grid"))]
    fn assert_percentage_size_with_cross_axis_constraint(display: Display) {
        for (size, max_size, expected) in [
            (Size { width: percent(1.0), height: auto() }, Size { width: auto(), height: length(40.0) }, (120.0, 40.0)),
            (Size { width: auto(), height: percent(1.0) }, Size { width: length(40.0), height: auto() }, (40.0, 240.0)),
        ] {
            for position in [Position::Relative, Position::Absolute] {
                let mut tree = TaffyTree::<()>::new();
                let child = tree
                    .new_leaf(Style { size, max_size, aspect_ratio: Some(2.0), position, ..Default::default() })
                    .unwrap();
                let parent = tree
                    .new_with_children(
                        Style {
                            display,
                            size: Size { width: length(120.0), height: length(240.0) },
                            align_items: AlignItems::START,
                            ..Default::default()
                        },
                        &[child],
                    )
                    .unwrap();
                tree.compute_layout(parent, Size::MAX_CONTENT).unwrap();
                let actual = tree.layout(child).unwrap().size;
                assert_eq!((actual.width, actual.height), expected, "{display:?} {position:?}");
            }
        }
    }

    #[cfg(feature = "flexbox")]
    #[test]
    fn flexbox_preserves_the_resolved_percentage_size() {
        assert_percentage_size_with_cross_axis_constraint(Display::Flex);
    }

    #[cfg(feature = "grid")]
    #[test]
    fn grid_preserves_the_resolved_percentage_size() {
        assert_percentage_size_with_cross_axis_constraint(Display::Grid);
    }

    #[cfg(feature = "block_layout")]
    #[test]
    fn block_layout_preserves_the_resolved_percentage_size() {
        assert_percentage_size_with_cross_axis_constraint(Display::Block);
    }
}
