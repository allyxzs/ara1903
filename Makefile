.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1903 demo
serve: build
	./bin/ara1903 serve
grafico: build
	./bin/ara1903 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1903 grafico /tmp/ara1903-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1903-grafico-check.svg
	./bin/ara1903 demo > /dev/null
	./bin/ara1903 scale exemplo/receita.json > /dev/null
clean:
	cargo clean
