use super::error::InvalidEANxError;
use super::gas_name;

use crate::constants::EAN_MIN_O2;

use dps_environment::DiveEnvironment;
use dps_units::{Bar, Meters, Percent};

use std::fmt;

/// Minimum Operating Depth for a hypoxic gas mix at a $\text{pp}\ce{O2}$ floor.
///
/// Produced by [`EANxBlend::minimod_at`](crate::prelude::EANxBlend::minimod_at). The blend method is erased at this
/// boundary because `MiniMOD` depends only on $\text{F}\ce{O2}$ and `ppo2_min`.
///
/// ```
/// use dps_gas::prelude::EANx;
/// use dps_units::{Bar, Percent};
/// let h10 = EANx::try_from(Percent::new(0.10).unwrap()).unwrap();
/// let m = h10.minimod_at(Bar::new(0.16));
/// assert_eq!(m.to_string(), "5.8 m");
/// // Bar displays with one decimal: 0.16 → "0.2 bar".
/// assert_eq!(m.summary().to_string(), "Hypoxic 10  MiniMOD 5.8 m  @ ppO₂ 0.2 bar");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(::serde::Serialize, ::serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "MiniMODShadow"))]
pub struct MiniMOD {
    depth: Meters,
    fo2: Percent,
    ppo2_min: Bar,
}

#[cfg(feature = "serde")]
#[derive(::serde::Deserialize)]
struct MiniMODShadow {
    depth: Meters,
    fo2: Percent,
    ppo2_min: Bar,
}

#[cfg(feature = "serde")]
impl TryFrom<MiniMODShadow> for MiniMOD {
    type Error = String;

    fn try_from(shadow: MiniMODShadow) -> Result<Self, Self::Error> {
        if shadow.fo2 < EAN_MIN_O2 {
            return Err(format!(
                "O₂ fraction {} is below the 10% minimum",
                shadow.fo2
            ));
        }

        Ok(Self {
            depth: shadow.depth,
            fo2: shadow.fo2,
            ppo2_min: shadow.ppo2_min,
        })
    }
}

impl MiniMOD {
    /// The minimum depth (0 m for normoxic mixes).
    ///
    /// ```
    /// use dps_gas::prelude::EANx;
    /// use dps_units::{Bar, Meters, Percent};
    /// # use approx::assert_relative_eq;
    /// let h10 = EANx::try_from(Percent::new(0.10).unwrap()).unwrap();
    /// assert_relative_eq!(h10.minimod_at(Bar::new(0.16)).depth(), Meters::new(5.84), epsilon = 0.01);
    /// ```
    #[must_use]
    pub const fn depth(self) -> Meters {
        self.depth
    }

    /// The $\ce{O2}$ fraction of the gas that produced this `MiniMOD`.
    ///
    /// ```
    /// use dps_gas::prelude::EANx;
    /// use dps_units::{Bar, Percent};
    /// let h10 = EANx::try_from(Percent::new(0.10).unwrap()).unwrap();
    /// assert_eq!(h10.minimod_at(Bar::new(0.16)).fo2(), Percent::new(0.10).unwrap());
    /// ```
    #[must_use]
    pub const fn fo2(self) -> Percent {
        self.fo2
    }

    /// The $\text{pp}\ce{O2}$ floor used to compute this `MiniMOD`.
    ///
    /// ```
    /// use dps_gas::prelude::EANx;
    /// use dps_units::{Bar, Percent};
    /// let h10 = EANx::try_from(Percent::new(0.10).unwrap()).unwrap();
    /// assert_eq!(h10.minimod_at(Bar::new(0.16)).ppo2_min(), Bar::new(0.16));
    /// ```
    #[must_use]
    pub const fn ppo2_min(self) -> Bar {
        self.ppo2_min
    }

    /// Full-detail formatter: `{gas name}  MiniMOD {depth}  @ ppO₂ {ppo2_min}`.
    ///
    /// ```
    /// use dps_gas::prelude::EANx;
    /// use dps_units::{Bar, Percent};
    /// let h10 = EANx::try_from(Percent::new(0.10).unwrap()).unwrap();
    /// // Bar displays with one decimal: 0.16 → "0.2 bar".
    /// assert_eq!(
    ///     h10.minimod_at(Bar::new(0.16)).summary().to_string(),
    ///     "Hypoxic 10  MiniMOD 5.8 m  @ ppO₂ 0.2 bar",
    /// );
    /// ```
    #[must_use]
    pub const fn summary(self) -> MiniMODSummary {
        MiniMODSummary(self)
    }

    // Widened to `pub` under `#[cfg(test)]` so tests in sibling modules can
    // construct `MiniMOD` directly without going through `EANxBlend::minimod_at`.
    #[cfg(not(test))]
    pub(super) fn new(
        fo2: Percent,
        ppo2_min: Bar,
        env: DiveEnvironment,
    ) -> Result<Self, InvalidEANxError> {
        Self::new_inner(fo2, ppo2_min, env)
    }

    #[cfg(test)]
    #[expect(
        missing_docs,
        clippy::missing_errors_doc,
        reason = "test-only visibility widening"
    )]
    pub fn new(
        fo2: Percent,
        ppo2_min: Bar,
        env: DiveEnvironment,
    ) -> Result<Self, InvalidEANxError> {
        Self::new_inner(fo2, ppo2_min, env)
    }

    fn new_inner(
        fo2: Percent,
        ppo2_min: Bar,
        env: DiveEnvironment,
    ) -> Result<Self, InvalidEANxError> {
        if fo2 < EAN_MIN_O2 {
            return Err(InvalidEANxError::O2TooLow(fo2));
        }

        let depth = env.depth(ppo2_min / fo2);

        Ok(Self {
            depth,
            fo2,
            ppo2_min,
        })
    }
}

impl TryFrom<(Percent, Bar)> for MiniMOD {
    type Error = InvalidEANxError;

    fn try_from((fo2, ppo2_min): (Percent, Bar)) -> Result<Self, Self::Error> {
        Self::new(fo2, ppo2_min, DiveEnvironment::standard())
    }
}

impl fmt::Display for MiniMOD {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.depth.fmt(f)
    }
}

impl From<MiniMOD> for Meters {
    /// ```
    /// use dps_gas::prelude::EANx;
    /// use dps_units::{Bar, Meters, Percent};
    /// let m = EANx::try_from(Percent::new(0.10).unwrap()).unwrap().minimod_at(Bar::new(0.16));
    /// assert_eq!(Meters::from(m), m.depth());
    /// ```
    fn from(m: MiniMOD) -> Self {
        m.depth
    }
}

/// Full-detail display: `{gas name}  MiniMOD {depth}  @ ppO₂ {ppo2_min}`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(::serde::Serialize, ::serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct MiniMODSummary(MiniMOD);

impl MiniMODSummary {
    /// Unwraps the inner [`MiniMOD`].
    #[must_use]
    pub const fn into_inner(self) -> MiniMOD {
        self.0
    }
}

impl From<MiniMOD> for MiniMODSummary {
    fn from(m: MiniMOD) -> Self {
        Self(m)
    }
}

impl fmt::Display for MiniMODSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}  MiniMOD {}  @ ppO\u{2082} {}",
            gas_name(self.0.fo2),
            self.0,
            self.0.ppo2_min
        )
    }
}

impl approx::AbsDiffEq for MiniMOD {
    type Epsilon = f64;

    fn default_epsilon() -> f64 {
        f64::default_epsilon()
    }

    fn abs_diff_eq(&self, other: &Self, epsilon: f64) -> bool {
        self.depth.abs_diff_eq(&other.depth, epsilon)
    }
}

impl approx::RelativeEq for MiniMOD {
    fn default_relative_epsilon() -> f64 {
        f64::default_relative_epsilon()
    }

    fn default_max_relative() -> f64 {
        f64::default_max_relative()
    }

    fn relative_eq(&self, other: &Self, epsilon: f64, max_relative: f64) -> bool {
        self.depth.relative_eq(&other.depth, epsilon, max_relative)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::eanx::InvalidEANxError;

    use dps_units::{Bar, Percent};

    use core::assert_matches;

    mod minimum_operating_depth {
        use super::*;

        #[test]
        fn display_shows_depth() -> Result<(), InvalidEANxError> {
            let m = MiniMOD::try_from((Percent::new(0.10)?, Bar::new(0.16)))?;

            assert_eq!(m.to_string(), "5.8 m");

            Ok(())
        }

        #[test]
        fn try_from_rejects_fo2_below_minimum() -> Result<(), InvalidEANxError> {
            let fo2 = Percent::new(0.09)?;

            assert_matches!(
                MiniMOD::try_from((fo2, Bar::new(0.16))),
                Err(InvalidEANxError::O2TooLow(_))
            );

            Ok(())
        }

        #[test]
        fn summary_formats_full_detail() -> Result<(), InvalidEANxError> {
            // Bar displays with one decimal: 0.16 → "0.2 bar". Use 0.2 for a clean round-trip.
            // minimod depth = (0.2 / 0.10 − 1.013) × 9.948 ≈ 9.82 m → "9.8 m"
            let m = MiniMOD::try_from((Percent::new(0.10)?, Bar::new(0.2)))?;

            assert_eq!(
                m.summary().to_string(),
                "Hypoxic 10  MiniMOD 9.8 m  @ ppO₂ 0.2 bar"
            );

            Ok(())
        }
    }

    mod mod_summary {
        use super::*;

        #[test]
        fn summary_formats_full_detail() -> Result<(), InvalidEANxError> {
            let m = MiniMOD::try_from((Percent::new(0.32)?, Bar::new(1.4)))?;

            assert_eq!(
                m.summary().to_string(),
                "EANx 32  MiniMOD 33.4 m  @ ppO₂ 1.4 bar"
            );

            Ok(())
        }

        #[test]
        fn into_inner_recovers_original_minimod() -> Result<(), InvalidEANxError> {
            let m = MiniMOD::try_from((Percent::new(0.10)?, Bar::new(0.16)))?;

            assert_eq!(m.summary().into_inner(), m);

            Ok(())
        }

        #[test]
        fn from_impl_matches_summary_method() -> Result<(), InvalidEANxError> {
            let m = MiniMOD::try_from((Percent::new(0.10)?, Bar::new(0.16)))?;

            assert_eq!(MiniMODSummary::from(m).to_string(), m.summary().to_string());

            Ok(())
        }
    }
}
