use game_audio::{Attenuation, Listener, distance_gain, spatialize, stereo_pan};

#[test]
fn gain_and_pan_follow_geometry_across_world_and_axis_scales() {
    // A 3-4-5 triangle gives an independent direction and distance oracle.
    for scale in [f32::from_bits(1), 1.0, 2_f32.powi(124)] {
        for axis in [f32::MIN_POSITIVE, 1.0, f32::MAX] {
            let listener = Listener {
                position: [0.0; 3],
                right: [axis, 0.0, 0.0],
            };
            let fade = Attenuation {
                min_distance: 2.0 * scale,
                max_distance: 8.0 * scale,
            };
            for sign in [-1.0, 1.0] {
                let source = [sign * 3.0 * scale, 4.0 * scale, 0.0];
                let (gain, pan) = spatialize(&listener, source, &fade);
                assert_eq!(gain, 0.5);
                assert_eq!(pan, sign * 0.6);
                assert_eq!(pan, stereo_pan(&listener, source, &fade));
                assert_eq!(
                    spatialize(&listener, [sign * scale, 0.0, 0.0], &fade),
                    (1.0, sign * 0.5)
                );
            }
        }
    }
}

#[test]
fn opposite_extremes_remain_directional_and_silent() {
    let listener = Listener {
        position: [-f32::MAX, 0.0, 0.0],
        ..Listener::default()
    };
    assert_eq!(
        spatialize(&listener, [f32::MAX, 0.0, 0.0], &Attenuation::default()),
        (0.0, 1.0)
    );
}

#[test]
fn bad_positions_are_silent_and_bad_axes_only_disable_pan() {
    let fade = Attenuation::default();
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let bad = [invalid, 0.0, 0.0];
        let mut listener = Listener::default();
        assert_eq!(spatialize(&listener, bad, &fade), (0.0, 0.0));
        listener.right = bad;
        assert_eq!(spatialize(&listener, [1.0, 0.0, 0.0], &fade), (1.0, 0.0));
        listener.position = bad;
        assert_eq!(spatialize(&listener, [1.0, 0.0, 0.0], &fade), (0.0, 0.0));
        assert_eq!(distance_gain(invalid, &fade), 0.0);
    }
}
