from ragcore.schemes import SearchResult, SearchHit
from logging import log


def test_schemes():
    search_hint = SearchHit(text=" somthing", source="something")
    search_res = SearchResult(hits=[search_hint])
    print(search_res, "\n")
    print(search_res.to_context())


test_schemes()
