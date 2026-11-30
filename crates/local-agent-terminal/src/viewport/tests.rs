use super::*;

#[derive(Clone, Copy)]
enum Action {
    Layout(usize, usize),
    To(usize, bool),
    By(i64),
    Start,
    End,
    Policy(Scrollbar),
    Active(bool),
    Tick(u64),
}
#[derive(Debug, PartialEq, Eq)]
struct Expected {
    scroll_top: usize,
    content_height: usize,
    viewport_height: usize,
    following_end: bool,
    follow_suppressed: bool,
    visible: bool,
    active: bool,
    width: usize,
    render_requests: usize,
    unconsumed: Option<i64>,
}
struct Scenario {
    name: &'static str,
    follow_end: bool,
    primary: bool,
    overscroll: Overscroll,
    scrollbar: Scrollbar,
    hide_ms: u64,
    width: usize,
    steps: &'static [(Action, Expected)],
}
struct GeometryCase {
    name: &'static str,
    content: usize,
    height: usize,
    top: usize,
    scrollbar: Scrollbar,
    rect: Rect,
    clip: Rect,
    include_hidden: bool,
    expected: Option<ScrollbarGeometry>,
    pointers: &'static [(i64, usize, usize)],
}
include!("tests/reference.rs");

#[test]
fn actual_original_state_timers_width_follow_suppression_and_overscroll() {
    let mut steps = 0;
    for scenario in ORIGINAL_SCENARIOS {
        let mut view = Viewport::new(Options {
            follow_end: scenario.follow_end,
            primary: scenario.primary,
            overscroll: scenario.overscroll,
            scrollbar: scenario.scrollbar,
            hide_delay: Duration::from_millis(scenario.hide_ms),
        });
        let mut now = Duration::ZERO;
        let mut requests = 0;
        let mut scrollbar = scenario.scrollbar;
        for (action, expected) in scenario.steps {
            let mut unconsumed = None;
            let changed = match *action {
                Action::Layout(content, height) => {
                    view.update_layout(content, height);
                    false
                }
                Action::To(row, disable) => view.scroll_to(row, disable, now),
                Action::By(lines) => {
                    let result = view.scroll_by(lines, now);
                    unconsumed = Some(result.unconsumed);
                    result.changed
                }
                Action::Start => view.scroll_to_start(now),
                Action::End => view.scroll_to_end(now),
                Action::Policy(value) => {
                    scrollbar = value;
                    view.set_scrollbar(value, now)
                }
                Action::Active(value) => view.set_active(value, now),
                Action::Tick(ms) => {
                    now += Duration::from_millis(ms);
                    view.poll(now)
                }
            };
            requests += usize::from(changed);
            let actual = Expected {
                scroll_top: view.scroll_top(),
                content_height: view.content_height(),
                viewport_height: view.viewport_height(),
                following_end: view.following_end(),
                follow_suppressed: view.follow_suppressed,
                visible: view.scrollbar_visible(),
                active: view.active(),
                width: view.content_width(scenario.width),
                render_requests: requests,
                unconsumed,
            };
            assert_eq!(&actual, expected, "{} step {}", scenario.name, steps);
            assert_eq!(view.options().primary, scenario.primary);
            assert_eq!(view.options().overscroll, scenario.overscroll);
            assert_eq!(view.scrollbar(), scrollbar);
            steps += 1;
        }
    }
    assert_eq!(ORIGINAL_SCENARIOS.len(), 26);
    assert_eq!(steps, 857);
}
#[test]
fn actual_original_geometry_clipping_minimum_thumb_and_pointer_mapping() {
    let mut points = 0;
    for case in ORIGINAL_GEOMETRY {
        let mut view = Viewport::new(Options {
            scrollbar: case.scrollbar,
            ..Options::default()
        });
        view.update_layout(case.content, case.height);
        view.scroll_to(case.top, false, Duration::ZERO);
        view.poll(Duration::from_secs(1));
        let actual = view.geometry(case.rect, case.clip, case.include_hidden);
        assert_eq!(actual, case.expected, "{}", case.name);
        if let Some(geometry) = actual {
            for &(y, grab, expected) in case.pointers {
                assert_eq!(
                    geometry.scroll_top_at(y, grab),
                    expected,
                    "{} at {y}, grab {grab}",
                    case.name
                );
                points += 1;
            }
        } else {
            assert!(case.pointers.is_empty());
        }
    }
    assert_eq!(ORIGINAL_GEOMETRY.len(), 637);
    assert_eq!(points, 872);
}
#[test]
fn large_integer_dimensions_and_extreme_pointer_coordinates_do_not_wrap() {
    let mut view = Viewport::new(Options {
        scrollbar: Scrollbar::Always,
        follow_end: true,
        ..Options::default()
    });
    view.update_layout(usize::MAX, 100);
    let rect = Rect {
        x: 0,
        y: 0,
        width: 100,
        height: 100,
    };
    let geometry = view.geometry(rect, rect, false).unwrap();
    assert_eq!(geometry.thumb_height, 2);
    assert_eq!(geometry.thumb_top, 98);
    assert_eq!(
        geometry.scroll_top_at(i64::MAX, usize::MAX),
        if usize::BITS == 64 {
            0
        } else {
            usize::MAX - 100
        }
    );
    assert_eq!(geometry.scroll_top_at(i64::MAX, 0), usize::MAX - 100);
    assert_eq!(geometry.scroll_top_at(i64::MIN, 0), 0);
    let result = view.scroll_by(i64::MIN, Duration::ZERO);
    assert!(result.changed);
    assert!(view.scroll_top() < view.max_scroll_top());
    assert_eq!(
        result.unconsumed,
        if usize::BITS == 64 {
            0
        } else {
            i64::MIN + (usize::MAX - 100) as i64
        }
    );
    assert!(
        view.geometry(
            Rect {
                x: i64::MAX,
                y: 0,
                width: 2,
                height: 100
            },
            rect,
            false
        )
        .is_none()
    );
    assert!(
        view.geometry(
            Rect {
                y: i64::MAX,
                ..rect
            },
            rect,
            false
        )
        .is_none()
    );
    let mut large = Viewport::new(Options {
        scrollbar: Scrollbar::Always,
        ..Options::default()
    });
    large.update_layout(1, usize::MAX);
    let huge = Rect {
        x: 0,
        y: 0,
        width: 1,
        height: usize::MAX,
    };
    assert_eq!(
        large.geometry(huge, huge, false).unwrap().thumb_height,
        usize::MAX
    );
    view.update_layout(0, usize::MAX);
    assert!(view.following_end());
    let result = view.scroll_by(i64::MAX, Duration::ZERO);
    assert_eq!(result.unconsumed, i64::MAX);
    assert_eq!(view.scroll_top(), 0);
}
#[test]
fn auto_expiry_is_polled_without_timers_and_active_state_holds_until_release() {
    let mut view = Viewport::new(Options {
        scrollbar: Scrollbar::Auto,
        ..Options::default()
    });
    view.update_layout(20, 5);
    assert!(view.scroll_to(1, false, Duration::MAX));
    assert!(view.scrollbar_visible());
    assert!(!view.poll(Duration::from_secs(1)));
    assert!(view.poll(Duration::MAX));
    assert!(!view.scrollbar_visible());
    assert!(!view.poll(Duration::MAX));
    assert!(view.set_active(true, Duration::ZERO));
    assert!(view.scrollbar_visible());
    assert!(!view.poll(Duration::MAX));
    assert!(view.set_active(false, Duration::from_secs(5)));
    assert!(!view.poll(Duration::from_millis(5999)));
    assert!(view.poll(Duration::from_secs(6)));
    assert!(!view.set_scrollbar(Scrollbar::Auto, Duration::ZERO));
    assert!(view.set_scrollbar(Scrollbar::Hidden, Duration::ZERO));
    assert!(!view.scrollbar_visible());
}
#[test]
fn geometry_cells_separate_track_thumb_and_outside_rows() {
    let mut view = Viewport::new(Options {
        scrollbar: Scrollbar::Always,
        ..Options::default()
    });
    view.update_layout(100, 10);
    view.scroll_to(50, false, Duration::ZERO);
    let rect = Rect {
        x: 2,
        y: 3,
        width: 12,
        height: 10,
    };
    let geometry = view.geometry(rect, rect, false).unwrap();
    for row in i64::MIN..=i64::MIN + 1 {
        assert_eq!(geometry.cell_at(row), None);
    }
    assert_eq!(geometry.cell_at(2), None);
    assert_eq!(geometry.cell_at(3), Some(ScrollbarCell::Track));
    assert_eq!(geometry.cell_at(7), Some(ScrollbarCell::Thumb));
    assert_eq!(geometry.cell_at(8), Some(ScrollbarCell::Thumb));
    assert_eq!(geometry.cell_at(9), Some(ScrollbarCell::Track));
    assert_eq!(geometry.cell_at(13), None);
    assert_eq!(geometry.cell_at(i64::MAX), None);
}

#[test]
fn actual_original_fractional_geometry_and_pointer_operation_order() {
    let mut points = 0;
    for case in ORIGINAL_ROUNDING {
        let mut view = Viewport::new(Options {
            scrollbar: case.scrollbar,
            ..Options::default()
        });
        view.update_layout(case.content, case.height);
        view.scroll_to(case.top, false, Duration::ZERO);
        let actual = view.geometry(case.rect, case.clip, false);
        assert_eq!(actual, case.expected, "{}", case.name);
        for &(y, grab, expected) in case.pointers {
            assert_eq!(
                actual.unwrap().scroll_top_at(y, grab),
                expected,
                "{} at {y}, grab {grab}",
                case.name
            );
            points += 1;
        }
    }
    assert_eq!(ORIGINAL_ROUNDING.len(), 194);
    assert_eq!(points, 3752);
}
