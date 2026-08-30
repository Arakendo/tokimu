use thiserror::Error;

/// AR-0038 direction-only presentation input for one world-space directional
/// light. This remains experimental while native/browser and independent-caller
/// evidence is gathered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExperimentalWorldDirectionalLight {
    direction_to_light: [f32; 3],
}

impl ExperimentalWorldDirectionalLight {
    pub fn new(direction_to_light: [f32; 3]) -> Result<Self, ExperimentalDirectionalLightError> {
        if !direction_to_light.iter().all(|value| value.is_finite()) {
            return Err(ExperimentalDirectionalLightError::NonFiniteDirection);
        }
        let length_squared = direction_to_light
            .iter()
            .map(|value| value * value)
            .sum::<f32>();
        if length_squared <= f32::EPSILON {
            return Err(ExperimentalDirectionalLightError::ZeroDirection);
        }
        let inverse_length = length_squared.sqrt().recip();
        Ok(Self {
            direction_to_light: direction_to_light.map(|value| value * inverse_length),
        })
    }

    pub const fn direction_to_light(self) -> [f32; 3] {
        self.direction_to_light
    }
}

impl Default for ExperimentalWorldDirectionalLight {
    fn default() -> Self {
        Self::new([0.35, 0.85, 0.45]).expect("built-in direction must be finite and nonzero")
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExperimentalDirectionalLightUpdateObservation {
    pub resource_set: crate::RenderResourceSetId,
    pub previous: ExperimentalWorldDirectionalLight,
    pub current: ExperimentalWorldDirectionalLight,
    pub provider_buffer_write: bool,
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ExperimentalDirectionalLightError {
    #[error("directional presentation-light direction must be finite")]
    NonFiniteDirection,
    #[error("directional presentation-light direction must be nonzero")]
    ZeroDirection,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_finite_nonzero_world_direction() {
        let light = ExperimentalWorldDirectionalLight::new([0.0, 0.0, 4.0]).unwrap();
        assert_eq!(light.direction_to_light(), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn rejects_missing_direction_meaning() {
        assert_eq!(
            ExperimentalWorldDirectionalLight::new([0.0; 3]),
            Err(ExperimentalDirectionalLightError::ZeroDirection)
        );
        assert_eq!(
            ExperimentalWorldDirectionalLight::new([f32::NAN, 0.0, 1.0]),
            Err(ExperimentalDirectionalLightError::NonFiniteDirection)
        );
    }
}
