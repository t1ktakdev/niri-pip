use niripip_core::{corner_placement, LogicalOutput, Margins, Placement};

#[test]
fn placement_keeps_the_whole_window_visible_when_gaps_do_not_fit() {
    for (w, h) in [(3840, 2160), (1920, 1080), (320, 200), (1, 1)] {
        let output = LogicalOutput {
            x: -100,
            y: 50,
            width: w,
            height: h,
            scale: 1.0,
        };
        for (ww, wh) in [
            (1, 1),
            (w / 2, h / 2),
            (w - 1, h - 1),
            (w, h),
            (w + 1, h + 1),
        ] {
            for gap in [0, 1, 18, 48] {
                for corner in [
                    Placement::TopLeft,
                    Placement::TopRight,
                    Placement::BottomLeft,
                    Placement::BottomRight,
                    Placement::Center,
                ] {
                    let p = corner_placement(output, (ww, wh), corner, gap, Margins::default());
                    assert!(p.x_percent >= 0.0 && p.y_percent >= 0.0);
                    assert!(
                        p.x_percent * f64::from(w) / 100.0 + f64::from(ww.min(w))
                            <= f64::from(w) + 1e-9
                    );
                    assert!(
                        p.y_percent * f64::from(h) / 100.0 + f64::from(wh.min(h))
                            <= f64::from(h) + 1e-9
                    );
                }
            }
        }
    }
}

#[test]
fn invalid_saved_coordinates_and_extreme_dimensions_are_bounded() {
    let output = LogicalOutput {
        x: 0,
        y: 0,
        width: 640,
        height: 360,
        scale: 1.25,
    };
    let max = Margins {
        left: u32::MAX,
        top: u32::MAX,
        right: u32::MAX,
        bottom: u32::MAX,
    };
    let plan = corner_placement(output, (640, 400), Placement::BottomRight, u32::MAX, max);
    assert_eq!((plan.x_percent, plan.y_percent), (0.0, 0.0));
    let bad = niripip_core::PlacementPlan {
        x_percent: f64::NAN,
        y_percent: -1.0,
    };
    assert_eq!(bad.fit_to_output(output, (480, 270)), plan);
    assert_eq!(
        bad.fit_to_output(
            LogicalOutput {
                width: 0,
                height: 0,
                ..output
            },
            (1, 1)
        ),
        plan
    );
}
