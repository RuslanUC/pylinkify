extern crate linkify;

use pyo3::prelude::pymodule;

#[pymodule(gil_used = false)]
mod pylinkify {
    use pyo3::prelude::*;
    use linkify::{LinkFinder, LinkKind};

    #[pyfunction]
    #[pyo3(signature = (text, require_scheme = false))]
    fn find_urls(text: String, require_scheme: bool) -> PyResult<Vec<(usize, usize)>> {
        let mut finder = LinkFinder::new();
        finder.kinds(&[LinkKind::Url]);
        finder.url_must_have_scheme(require_scheme);

        let links: Vec<_> = finder.links(text.as_str()).collect();
        let mut result: Vec<(usize, usize)> = vec!();


        for link in links.iter() {
            result.push((link.start(), link.end()));
        }

        Ok(result)
    }
}
