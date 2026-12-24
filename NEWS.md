# heck (development version)

* fix wrong results and errors for text that isn't encoded as UTF-8, such as Latin-1. Text is now converted to UTF-8 first, and text that can't be converted gives an error

# heck 0.1.7

* fixed url redirect

# heck 0.1.6

* bump `extendr-api` to 0.9
* fix build failure caused by the package's own crate sharing the name `heck` with its `heck` dependency
* fix deprecated `Rstr::as_str()` usage
* fix build on Windows ARM64 (#16)

# heck 0.1.5

* Addresses non API changes

# heck 0.1.4

* bump extendr version to resolve cran issue (#11)

# heck 0.1.3

* bump `extendr` to 0.7.1 to fix (#5). Thanks to @JosiahParry and @CGMossa fixing issue upstream
* update configure to use `tools/msrv.R`

# heck 0.1.2

* set `rustc` version in description

# heck 0.1.1

* set extendr cargo to 0.7.0 to address cran issue.

# heck 0.1.0

* Initial CRAN submission.
