use crate::models::CodeError;

#[derive(Debug)]
pub enum ErrorIziMarket {
    Request(reqwest::Error),
    JsonError(serde_json::Error),
    Api(CodeError)
}

impl From<reqwest::Error> for ErrorIziMarket{
    fn from(value: reqwest::Error) -> Self {
        ErrorIziMarket::Request(value)
    }
}

impl From<serde_json::Error> for ErrorIziMarket{
    fn from(value: serde_json::Error) -> Self {
        ErrorIziMarket::JsonError(value)
    }
}

impl From<CodeError> for ErrorIziMarket{
    fn from(value: CodeError) -> Self {
        ErrorIziMarket::Api(value)
    }
}