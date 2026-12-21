use crate::manifest::Attenuation;

/// The listener pose: position and the world-space direction of the listener's right ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub position: [f32; 3],
    pub right: [f32; 3],
}

impl Default for Listener {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            right: [1.0, 0.0, 0.0],
        }
    }
}

/// Linear distance fade: 1 up to `min_distance`, 0 from `max_distance`.
pub fn distance_gain(distance: f32, attenuation: &Attenuation) -> f32 {
    let Attenuation {
        min_distance,
        max_distance,
    } = *attenuation;
    if !distance.is_finite() {
        0.0
    } else if distance <= min_distance {
        1.0
    } else if distance >= max_distance {
        0.0
    } else {
        1.0 - (distance - min_distance) / (max_distance - min_distance)
    }
}

/// Stereo pan in `-1.0..=1.0` (left..right): the cosine between the listener's right axis
/// and the direction to the source. Inside `min_distance` the pan narrows linearly towards
/// the centre so a source passing through the listener does not flip sides abruptly.
///
/// Backends apply it with an equal-power law (kira `Panning`, Web Audio `StereoPannerNode`).
pub fn stereo_pan(listener: &Listener, source: [f32; 3], attenuation: &Attenuation) -> f32 {
    spatialize(listener, source, attenuation).1
}

/// Computes gain and pan together. Invalid positions are silent and centred.
/// A missing or non-finite right axis disables only the directional effect.
pub fn spatialize(listener: &Listener, source: [f32; 3], attenuation: &Attenuation) -> (f32, f32) {
    // Widen before subtracting because opposite finite positions can be
    // farther apart than f32::MAX. Every squared f32 displacement fits f64.
    let offset = std::array::from_fn(|i| f64::from(source[i]) - f64::from(listener.position[i]));
    let distance = dot(offset, offset).sqrt();
    if !distance.is_finite() {
        return (0.0, 0.0);
    }
    let gain = distance_gain(distance as f32, attenuation);
    let right = listener.right.map(f64::from);
    let right_len = dot(right, right).sqrt();
    if distance == 0.0 || right_len == 0.0 || !right_len.is_finite() {
        return (gain, 0.0);
    }
    // Dividing by the near radius inside it applies the linear narrowing
    // without first dividing by a tiny distance and multiplying it back in.
    let radius = distance.max(f64::from(attenuation.min_distance));
    let pan = dot(offset, right) / (radius * right_len);
    (gain, pan.clamp(-1.0, 1.0) as f32)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
