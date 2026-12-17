.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1307 demo
serve: build
	./bin/ara1307 serve
grafico: build
	./bin/ara1307 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1307 grafico /tmp/ara1307-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1307-grafico-check.svg
	./bin/ara1307 demo > /dev/null
	./bin/ara1307 audit exemplo/registros.json > /dev/null
clean:
	cargo clean
