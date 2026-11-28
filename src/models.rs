use std::{collections::{HashMap, HashSet}, net::IpAddr};

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub status: bool
}

#[derive(Debug, Deserialize)]
pub struct ApiResponseError {
    pub message: String,
    pub code: CodeError

}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodeError {
    #[serde(rename = "public_api_key_invalid")]
    PublicApiKeyInvalid,
    #[serde(rename = "account_blocked")]
    AccountBlocked,
    #[serde(rename = "too_many_requests")]
    TooManyRequests,
    #[serde(rename = "site_maintenance")]
    SiteMaintenance,
    #[serde(rename = "subcategory_not_found")]
    SubcategoryNotFound
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Me{
    pub user_id: String,
    pub username: String,
    pub key: Option<Key>
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key{
    pub id: String,
    pub name: String,
    pub prefix: String,
    pub scopes: HashSet<Scope>,
    pub expires_at: DateTime<FixedOffset>,
    pub expired: bool,
    pub last_used_at: DateTime<FixedOffset>,
    pub last_used_ip: IpAddr,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    #[serde(rename = "account:read")]
    AccountRead,
    #[serde(rename = "balance:read")]
    BalanceRead,
    #[serde(rename = "products:read")]
    ProductsRead,
    #[serde(rename = "products:write")]
    ProductsWrite,
    #[serde(rename = "stock:read")]
    StockRead,
    #[serde(rename = "stock:write")]
    StockWrite,
    #[serde(rename = "catalog:read")]
    CatalogRead,
    #[serde(rename = "orders:read")]
    OrdersRead,
    #[serde(rename = "orders:write")]
    OrdersWrite,
    #[serde(rename = "orders:cancel")]
    OrdersCancel,
    #[serde(rename = "analytics:read")]
    AnalyticsRead,
    #[serde(rename = "webhooks")]
    Webhooks,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Account{
    pub id: String,
    pub number: u64,
    pub username: String,
    pub custom_title: Option<String>,
    pub registered_at: DateTime<FixedOffset>,
    pub avatar: Option<AccountAvatar>,
    pub stats: AccountStats,
    pub rating: AccountRating,

}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AccountAvatar {
    pub original: String,
    pub thumb: String,
    pub medium: String,
}


#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AccountStats {
    pub products: u64,
    pub sales: u64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AccountRating {
    pub average: Option<f64>,
    pub reviews_count: u64,
}


#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Balance{
    pub balance: BalanceData,
    pub held: BalanceData,
    pub available: BalanceData,
    pub spend_only: BalanceData,
    pub currency: String
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BalanceData{
    pub amount_minor: u64,
    pub currency: String
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CatalogTree{
    pub items: Vec<Item>
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Item{
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub subcategories: Vec<Subcategory>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Subcategory{
    pub id: u64,
    pub slug: String,
    pub name: String,
    #[serde(rename="type")]
    pub typ: String,
    pub unit_name: Option<String>
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubcategoriesSchema{
    pub version: String,
    pub subcategory: SubcategoryMore,
    pub settings: SubcategorySettings,
    pub fields: Vec<SubcategoryField>
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubcategoryMore{
    pub id: u64,
    pub slug: String,
    pub name: String,
    #[serde(rename="type")]
    pub typ: String,
    pub unit_name: Option<String>,
    pub showcase: Option<String>,
    pub category: Category

}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Category{
    pub id: u16,
    pub slug: String,
    pub name: String
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubcategorySettings{
    pub min_price_minor: u64,
    pub max_price_minor: u64,
    pub min_listing_quantity: u64,
    pub max_listing_quantity: u64,
    pub min_order_quantity: u64,
    pub max_order_quantity: u64,
    pub verified_sellers_only: bool,
    pub premoderation: bool,
    pub delivery_hours: u64
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubcategoryField{
    pub key: String,
    pub label: String,
    pub hint: Option<String>,
    #[serde(rename="type")]
    pub typ: String,
    pub source: SourceType,
    pub required: bool,
    pub rules: HashMap<String, serde_json::Value>,
    pub unit: Option<String>,
    pub visible_if: Option<SubcategoryVisibleIf>,
    pub hidden_if: Option<SubcategoryVisibleIf>,
    pub group_axis: bool,
    pub options: Vec<SubcategoryOptions>


}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceType{
    Seller,
    Delivery
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubcategoryVisibleIf{
    pub field: String,
    pub op: String,
    pub value: ConditionValue
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum ConditionValue {
    String(String),
    List(Vec<String>),
    Bool(bool),
    Int(i64),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SubcategoryOptions{
    pub id: u64,
    pub slug: String,
    pub label: String,
    pub group: Option<String>,
    pub custom: bool
}