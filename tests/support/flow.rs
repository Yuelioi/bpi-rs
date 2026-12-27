use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{BpiError, BpiResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbeFlow {
    pub name: String,
    pub steps: Vec<ProbeFlowStep>,
}

impl ProbeFlow {
    pub fn from_slice(bytes: &[u8]) -> BpiResult<Self> {
        let raw: RawProbeFlow = serde_json::from_slice(bytes)?;
        raw.try_into()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbeFlowStep {
    pub name: String,
    pub contract: serde_json::Value,
    pub extract: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct RawProbeFlow {
    name: String,
    steps: Vec<RawProbeFlowStep>,
}

#[derive(Debug, Deserialize)]
struct RawProbeFlowStep {
    name: String,
    contract: serde_json::Value,
    #[serde(default)]
    extract: BTreeMap<String, String>,
}

impl TryFrom<RawProbeFlow> for ProbeFlow {
    type Error = BpiError;

    fn try_from(raw: RawProbeFlow) -> Result<Self, Self::Error> {
        if raw.steps.is_empty() {
            return Err(BpiError::invalid_parameter(
                "steps",
                "flow must contain at least one step",
            ));
        }

        Ok(Self {
            name: raw.name,
            steps: raw
                .steps
                .into_iter()
                .map(|step| ProbeFlowStep {
                    name: step.name,
                    contract: step.contract,
                    extract: step.extract,
                })
                .collect(),
        })
    }
}
