pub mod models;
pub mod error;

use serde::de::DeserializeOwned;
use reqwest::{Client, Method,};
use std::borrow::Cow;

use crate::{error::ErrorIziMarket, models::{ApiResponse, ApiResponseError}};


const API_URL: &'static str = "https://api.izi.market/api/public/v1";

pub struct IziMarket{
    client: Client,
    token: String
}

impl IziMarket {
    pub fn new(token: impl ToString) -> Self{
        Self { client: reqwest::Client::new(), token: token.to_string() }
    }

    async fn request<'a, T: DeserializeOwned>(&self, endpoint: Cow<'a, str>, method: Method) -> Result<T, ErrorIziMarket>{
        let url = format!("{}{}", API_URL, endpoint);
        let response = self.client
            .request(method, url)
            .bearer_auth(&self.token)
            .send()
            .await?;
        let status = response.status();
        let body = response.text().await?;
        #[cfg(test)]
        println!("RAW RESPONSE ({}): {}", status, body);
        if !status.is_success() {
            let err_res = serde_json::from_str::<ApiResponse<ApiResponseError>>(&body)?;
            return Err(err_res.data.code.into());
        }

        let parsed = serde_json::from_str::<ApiResponse<T>>(&body)?;
        Ok(parsed.data)
    }

    pub async fn me(&self) -> Result<models::Me, ErrorIziMarket>{
        self.request::<models::Me>(Cow::Borrowed("/me"), Method::GET).await
    }

    pub async fn account(&self) -> Result<models::Account, ErrorIziMarket>{
        self.request::<models::Account>(Cow::Borrowed("/account"), Method::GET).await
    }

    pub async fn balance(&self) -> Result<models::Balance, ErrorIziMarket>{
        self.request::<models::Balance>(Cow::Borrowed("/balance"), Method::GET).await
    }

    pub async fn catalog_tree(&self) -> Result<models::CatalogTree, ErrorIziMarket>{
        self.request::<models::CatalogTree>(Cow::Borrowed("/catalog/tree"), Method::GET).await
    }

    pub async fn subcategories_schema(&self, subcategory: u64) -> Result<models::SubcategoriesSchema, ErrorIziMarket>{
        let endpoint = format!("/catalog/subcategories/{subcategory}/schema");
        self.request::<models::SubcategoriesSchema>(Cow::Owned(endpoint), Method::GET).await
    }

}


#[cfg(test)]
mod tests{
    use reqwest::header::FORWARDED;

use crate::{IziMarket, error::ErrorIziMarket, models::CodeError};

    fn create_client() -> IziMarket {
        let token = "izp_ePpdQJnCDWTUnU830IpICCBPHzpMgDGlQ5ni2CQMeNhuzWLF";
        IziMarket::new(&token)
    }
    #[tokio::test]
    async fn test_get_point_if_no_have_data() {
        let client = create_client();
        
        let me = client.me().await.unwrap();
        let account = client.account().await.unwrap();
        let balance = client.balance().await.unwrap();
        let catalog_tree = client.catalog_tree().await.unwrap();
        let subcat_ids: Vec<u64> = catalog_tree
            .items
            .iter()
            .flat_map(|item| &item.subcategories) 
            .map(|subcat| subcat.id)              
            .take(10)                             
            .collect();   
        println!("{:?}", me);
        println!("{:?}", account);
        println!("{:?}", balance);
        println!("{:?}", catalog_tree);
        for i in subcat_ids{
            let g = client.subcategories_schema(i).await.unwrap();
            println!("{:?}", g);
        }
        
    }

    #[tokio::test]
    async fn test_get_me_with_error() {
        let client = create_client();
        loop {
            match client.me().await{
                Ok(_) => {}
                Err(e) => {
                    match e {
                        ErrorIziMarket::Api(d) => {assert_eq!(d, CodeError::TooManyRequests);break;},
                        _ => panic!("Error request")
                    }
                }
            }
        }
        
    }
}