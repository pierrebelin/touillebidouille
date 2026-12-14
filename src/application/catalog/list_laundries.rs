use crate::domain::catalog::{CatalogError, Laundry, LaundryCatalog};

pub struct ListLaundries<C: LaundryCatalog> {
    catalog: C,
}

impl<C: LaundryCatalog> ListLaundries<C> {
    pub fn new(catalog: C) -> Self {
        Self { catalog }
    }

    pub async fn execute(&self) -> Result<Vec<Laundry>, CatalogError> {
        let laundries = self.catalog.list_laundries().await?;
        Ok(laundries.into_iter().filter_map(Laundry::visible).collect())
    }
}
