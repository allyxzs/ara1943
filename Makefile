.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1943 demo
grafico:
	./bin/ara1943 grafico assets/grafico.svg
serve:
	./bin/ara1943 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1943 grafico /tmp/ara1943-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1943-grafico-check.svg
	./bin/ara1943 demo > /dev/null
	./bin/ara1943 seeds exemplo/seeds.json > /dev/null
clean:
	cargo clean
