use crate::error::ApiError;
use validator::Validate;

pub fn validate_payload<T: Validate>(payload: &T) -> Result<(), ApiError> {
    payload.validate().map_err(ApiError::from_validation_errors)
}
