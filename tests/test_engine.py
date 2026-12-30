import pytest
import check_rag

def test_engine_index_directory(tmp_path):
    (tmp_path / "a.md").write_text("Rust and PyO3 make Python fast", encoding="utf-8")
    (tmp_path / "b.txt").write_text("Today I ate ramen", encoding="utf-8")
    engine = check_rag.SearchEngine(chunk_size=100, overlap=10)
    count = engine.index_directory(str(tmp_path))
    assert count == 2
    hits = engine.search("rust pyo3", top_k=1)
    assert len(hits) == 1
    assert hits[0].source.endswith("a.md")

def test_engine_add_and_search():
    engine = check_rag.SearchEngine(chunk_size=30, overlap=5)
    count1 = engine.add_text("rust.md", "一段超過 30 字、講 Rust 和 PyO3 加速 Python 的文字...")
    count2 = engine.add_text("food.md", "今天晚餐吃拉麵")

    assert count1 >= 2
    assert len(engine) == count1 + count2

    hits = engine.search("rust pyo3", top_k=2)

    assert len(hits) >= 1
    assert hits[0].source == "rust.md"
    assert hits[0].score > 0

def test_engine_default_parameters():
    engine = check_rag.SearchEngine()
    engine.add_text("guide.md", "Rust and Python work well together")
    hits = engine.search("Rust")
    assert len(hits) == 1
    assert hits[0].source == "guide.md"

def test_engine_invalid_init():
    with pytest.raises(ValueError):
        assert check_rag.SearchEngine(0, 0)
    with pytest.raises(ValueError):
        assert check_rag.SearchEngine(10, 10)