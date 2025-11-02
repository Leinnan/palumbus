use actix_web::web::Query;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Copy, Clone, Debug)]
pub struct CratesListQuery {
    #[serde(default)]
    pub page: usize,
    #[serde(default = "CratesListQuery::default_items_per_page")]
    pub items_per_page: usize,
}

impl From<Option<Query<CratesListQuery>>> for CratesListQuery {
    fn from(value: Option<Query<CratesListQuery>>) -> Self {
        value.map(|q| q.into_inner()).unwrap_or_default()
    }
}

impl CratesListQuery {
    pub fn build(value: impl Into<CratesListQuery>) -> Self {
        value.into()
    }
    #[inline]
    pub fn get_offset(&self) -> usize {
        self.page.saturating_sub(1)
    }

    #[inline]
    pub fn pages_amount(&self, length: usize) -> usize {
        length.div_ceil(self.items_per_page())
    }

    #[inline]
    pub fn get_pagination(&self, pages_amount: usize) -> Pagination {
        Pagination::new(self.page, pages_amount)
    }

    #[inline]
    pub fn items_per_page(&self) -> usize {
        self.items_per_page
    }

    #[inline]
    fn default_items_per_page() -> usize {
        10
    }
}

impl Default for CratesListQuery {
    fn default() -> Self {
        Self {
            page: 1,
            items_per_page: 10,
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Pagination {
    pub display: bool,
    pub previous: Option<usize>,
    pub next: Option<usize>,
    pub nr: usize,
    pub amount: usize,
}

impl Pagination {
    #[inline]
    pub fn new(nr: usize, max_page: usize) -> Pagination {
        let nr = nr.max(1);
        Self {
            display: max_page > 1,
            previous: if nr <= 1 { None } else { Some(nr - 1) },
            next: if nr < max_page { Some(nr + 1) } else { None },
            nr,
            amount: max_page,
        }
    }
}
