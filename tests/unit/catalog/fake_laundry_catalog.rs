use touillebidouille::domain::catalog::{CatalogError, Laundry, LaundryCatalog};

pub struct FakeLaundryCatalog {
    laundries: Vec<Laundry>,
}

impl FakeLaundryCatalog {
    pub fn with(laundries: Vec<Laundry>) -> Self {
        Self { laundries }
    }
}

impl LaundryCatalog for FakeLaundryCatalog {
    async fn list_laundries(&self) -> Result<Vec<Laundry>, CatalogError> {
        Ok(self.laundries.clone())
    }
}
