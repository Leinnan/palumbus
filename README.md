# palumbus

Palumbus is an alternate [Cargo registry][registry] build with actix-web. 
On start of the server it reads `stored_crates` directory and serves them as a registry.

[registry]: https://doc.rust-lang.org/cargo/reference/registries.html

## Thanks

Big thanks to the author of [margo](https://github.com/integer32llc/margo) which served as both an inspiration for this project and some of the initial code for the package parsing was taken from it.