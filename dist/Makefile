all:
	cargo build
	cp target/debug/compilo_rust compilo_rust


dist: all 
	rm -rf dist
	mkdir -p dist/test
	mkdir -p dist/src
	cp ../test/*.c dist/test
	cp src/cless_type.rs src/tools.rs src/parse_helper.rs src/generate.rs dist/src
	cp --update target/debug/build/compilo_rust-*/out/cless.rs dist/src
	cp Cargo.toml dist
	sed -e "/build-dependencies/d" -e "/lalrpop =/d" Cargo.toml > dist/Cargo.toml
	sed -e "/use lalrpop_util::lalrpop_mod;/d" -e "s/lalrpop_mod!(pub cless);/mod cless;/g" src/main.rs > dist/src/main.rs
	cp Makefile dist