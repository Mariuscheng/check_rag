import pytest
import check_rag


def test_chunk_text_basic():
    result = check_rag.chunk_text("abcdefghij", 4, 1)
    assert result == ["abcd", "defg", "ghij"]


def test_chunk_text_invalid_params():
    # with pytest.raises(ValueError) 的意思是：
    # 「預期縮排裡這行一定會拋出 ValueError；有拋出才算測試通過！」
    with pytest.raises(ValueError):
        check_rag.chunk_text("abcdef", 0, 0)

def test_chunk_text_chinese_and_emoji():
    result = check_rag.chunk_text("你好😀世界", 3, 1)
    assert result == ["你好😀", "😀世界"]