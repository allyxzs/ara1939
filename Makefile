.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1939 demo
serve: build
	./bin/ara1939 serve
grafico: build
	./bin/ara1939 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1939 grafico /tmp/ara1939-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1939-grafico-check.svg
	./bin/ara1939 demo > /dev/null
	./bin/ara1939 balance exemplo/scraps.json > /dev/null
clean:
	cargo clean
