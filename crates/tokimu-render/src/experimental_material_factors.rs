use crate::Color;

/// AR-0040's fixed, feature-gated input for one opaque 3D provider experiment.
///
/// This deliberately does not establish a general PBR material, parameter
/// packing ABI, texture contract, or live material-update transaction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExperimentalOpaqueMaterialFactors {
    base_color_factor: Color,
    metallic_factor: f32,
    perceptual_roughness_factor: f32,
}

impl ExperimentalOpaqueMaterialFactors {
    pub fn new(
        base_color_factor: Color,
        metallic_factor: f32,
        perceptual_roughness_factor: f32,
    ) -> Result<Self, ExperimentalMaterialFactorError> {
        let color = [
            base_color_factor.r,
            base_color_factor.g,
            base_color_factor.b,
            base_color_factor.a,
        ];
        if color.iter().any(|value| !value.is_finite()) {
            return Err(ExperimentalMaterialFactorError::NonFiniteBaseColor);
        }
        if color.iter().any(|value| !(0.0..=1.0).contains(value)) {
            return Err(ExperimentalMaterialFactorError::BaseColorOutsideUnitRange);
        }
        if base_color_factor.a != 1.0 {
            return Err(ExperimentalMaterialFactorError::RequiresOpaqueBaseColor);
        }
        validate_unit_factor("metallic", metallic_factor)?;
        validate_unit_factor("perceptual roughness", perceptual_roughness_factor)?;
        Ok(Self {
            base_color_factor,
            metallic_factor,
            perceptual_roughness_factor,
        })
    }

    pub const fn base_color_factor(self) -> Color {
        self.base_color_factor
    }

    pub const fn metallic_factor(self) -> f32 {
        self.metallic_factor
    }

    pub const fn perceptual_roughness_factor(self) -> f32 {
        self.perceptual_roughness_factor
    }
}

#[derive(Clone, Debug, thiserror::Error, PartialEq)]
pub enum ExperimentalMaterialFactorError {
    #[error("experimental base-colour factor must be finite")]
    NonFiniteBaseColor,
    #[error("experimental base-colour factor must remain within [0, 1]")]
    BaseColorOutsideUnitRange,
    #[error("experimental material-factor presentation is opaque-only")]
    RequiresOpaqueBaseColor,
    #[error("experimental {name} factor {value} must be finite and within [0, 1]")]
    InvalidUnitFactor { name: &'static str, value: f32 },
}

fn validate_unit_factor(
    name: &'static str,
    value: f32,
) -> Result<(), ExperimentalMaterialFactorError> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(ExperimentalMaterialFactorError::InvalidUnitFactor { name, value });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_finite_opaque_unit_factors() {
        let factors =
            ExperimentalOpaqueMaterialFactors::new(Color::rgba(0.8, 0.25, 0.1, 1.0), 0.45, 0.55)
                .unwrap();
        assert_eq!(factors.metallic_factor(), 0.45);
        assert_eq!(factors.perceptual_roughness_factor(), 0.55);
        assert!(matches!(
            ExperimentalOpaqueMaterialFactors::new(Color::rgb(1.0, 1.0, 1.0), f32::NAN, 0.5),
            Err(ExperimentalMaterialFactorError::InvalidUnitFactor {
                name: "metallic",
                ..
            })
        ));
        assert_eq!(
            ExperimentalOpaqueMaterialFactors::new(Color::rgba(1.0, 1.0, 1.0, 0.5), 0.0, 0.5,),
            Err(ExperimentalMaterialFactorError::RequiresOpaqueBaseColor)
        );
    }
}
