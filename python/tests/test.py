from ragcore.schemes import SearchResult, SearchHit
import unittest
from logging import log
from ragcore._rust import double


class TestCase(unittest.TestCase):
    def test_schemes(self):
        search_hint = SearchHit(text=" somthing", source="something")
        search_res = SearchResult(hits=[search_hint])
        print(search_res, "\n")
        print(search_res.to_context())
        print(" basic schemes testing passed \n")

    def maturin_check(self):
        self.assertEqual(4.4, double(2.2))
        print("maturin_check has been completed seccefully")
        print(double(33))

    def run_tests(self):
        self.maturin_check()
        self.test_schemes()


test = TestCase()
test.run_tests()
