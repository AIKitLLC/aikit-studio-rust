//! The filters and paging of GET /organizations, as `PrismaOrganizationQueryService.
//! getOrganizations` applies them (lumilink-be 7732475), measured on the old Worker 2026-12-22.
//!
//! WHY the numbers stay f64: the old query takes `page` and `limit` from `z.coerce.number()`
//! without int or range checks, does the arithmetic in JS doubles, and echoes them back. D1
//! then binds LIMIT and OFFSET as they are, so the rules below copy what SQLite does with a
//! double: a value that is not a whole i64 is "datatype mismatch" (500), a negative LIMIT
//! means no limit, a negative OFFSET means 0.

/// The query after zod (`ListOrganizationsQuerySchema`), with JS coercions already applied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrgListQuery {
    /// "Active" or "Inactive".
    pub status: Option<&'static str>,
    pub search: Option<String>,
    /// `Number(value)`; "" reads as 0.
    pub parent_id: Option<f64>,
    /// `Boolean(value)`: any non-empty text is true, "false" included.
    pub root_only: bool,
    pub include_deleted: bool,
    pub page: Option<f64>,
    pub limit: Option<f64>,
}

/// LIMIT or OFFSET cannot be bound: the old query fails and answers 500.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unbindable;

/// What the store runs and what the answer echoes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paging {
    /// `filters.page || 1`, echoed as is.
    pub page: f64,
    /// `filters.limit || 10`, echoed as is.
    pub limit: f64,
    /// `None` when the limit is negative: SQLite then returns every row.
    pub sql_limit: Option<i64>,
    pub sql_offset: i64,
}

impl Paging {
    pub fn new(page: Option<f64>, limit: Option<f64>) -> Result<Self, Unbindable> {
        // `x || d`: 0 and -0 are falsy (NaN never passes zod).
        let page = page.filter(|p| *p != 0.0).unwrap_or(1.0);
        let limit = limit.filter(|l| *l != 0.0).unwrap_or(10.0);
        let skip = (page - 1.0) * limit;
        let sql_limit = sqlite_int(limit).ok_or(Unbindable)?;
        let sql_offset = sqlite_int(skip).ok_or(Unbindable)?;
        Ok(Self {
            page,
            limit,
            sql_limit: (sql_limit >= 0).then_some(sql_limit),
            sql_offset: sql_offset.max(0),
        })
    }

    /// `Math.ceil(total / limit)`; negative when the limit is (-6 for 6 rows and limit -1).
    pub fn total_pages(&self, total: u64) -> f64 {
        (total as f64 / self.limit).ceil()
    }
}

/// SQLite's MustBeInt on a bound double: whole and inside i64, else datatype mismatch.
fn sqlite_int(x: f64) -> Option<i64> {
    const TWO_63: f64 = 9_223_372_036_854_775_808.0;
    (x.fract() == 0.0 && (-TWO_63..TWO_63).contains(&x)).then_some(x as i64)
}

/// `parentId = ${n}` against an INTEGER column: only a whole number inside i64 can match.
/// `Some(None)` = the filter is on and matches no row.
pub fn parent_filter(parent_id: Option<f64>) -> Option<Option<i64>> {
    parent_id.map(sqlite_int)
}

/// `likeContains`: `%text%` with `\`, `%` and `_` escaped (ESCAPE '\'), then ASCII lower
/// case, because SQLite's LIKE folds A-Z only. The store lowers the columns the same way.
pub fn search_pattern(search: &str) -> String {
    let mut out = String::with_capacity(search.len() + 2);
    out.push('%');
    for c in search.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c.to_ascii_lowercase());
    }
    out.push('%');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paging(page: Option<f64>, limit: Option<f64>) -> Result<Paging, Unbindable> {
        Paging::new(page, limit)
    }

    #[test]
    fn zero_reads_as_the_default() {
        let p = paging(Some(0.0), Some(-0.0)).unwrap();
        assert_eq!(
            (p.page, p.limit, p.sql_limit, p.sql_offset),
            (1.0, 10.0, Some(10), 0)
        );
    }

    #[test]
    fn negative_limit_means_every_row_and_negative_pages() {
        let p = paging(Some(2.0), Some(-1.0)).unwrap();
        assert_eq!((p.sql_limit, p.sql_offset), (None, 0));
        assert_eq!(p.total_pages(6), -6.0);
        assert_eq!(paging(None, Some(-4.0)).unwrap().total_pages(6), -1.0);
        assert_eq!(paging(None, Some(-1.0)).unwrap().total_pages(0), 0.0);
    }

    #[test]
    fn negative_page_reads_from_the_start() {
        let p = paging(Some(-1.0), Some(2.0)).unwrap();
        assert_eq!((p.page, p.sql_offset), (-1.0, 0));
    }

    #[test]
    fn fractions_bind_only_when_the_product_is_whole() {
        assert_eq!(paging(Some(1.5), Some(2.0)).unwrap().sql_offset, 1);
        assert_eq!(paging(Some(0.75), Some(4.0)).unwrap().sql_offset, 0);
        assert_eq!(paging(Some(1.5), Some(3.0)), Err(Unbindable));
        assert_eq!(paging(Some(0.5), Some(3.0)), Err(Unbindable));
        assert_eq!(paging(None, Some(2.5)), Err(Unbindable));
    }

    #[test]
    fn limits_past_i64_do_not_bind() {
        assert_eq!(
            paging(None, Some(9.2e18)).unwrap().sql_limit,
            Some(9_200_000_000_000_000_000)
        );
        assert_eq!(paging(None, Some(9.3e18)), Err(Unbindable));
        assert_eq!(paging(None, Some(1e21)), Err(Unbindable));
        assert_eq!(paging(Some(1e20), Some(1.0)), Err(Unbindable));
    }

    #[test]
    fn parent_filter_matches_whole_numbers_only() {
        assert_eq!(parent_filter(None), None);
        assert_eq!(parent_filter(Some(1.0)), Some(Some(1)));
        assert_eq!(parent_filter(Some(0.0)), Some(Some(0)));
        assert_eq!(parent_filter(Some(1.5)), Some(None));
    }

    #[test]
    fn search_escapes_wildcards_and_folds_ascii_only() {
        assert_eq!(search_pattern("A_b%c\\"), "%a\\_b\\%c\\\\%");
        assert_eq!(search_pattern("ÉZ"), "%Éz%");
    }
}
