from __future__ import annotations

import unittest
from datetime import timedelta

import promql_parser


class TestDuration(unittest.TestCase):
    def test_parse_duration_matches_documented_timedeltas(self) -> None:
        self.assertEqual(promql_parser.parse_duration("1h"), timedelta(seconds=3600))
        self.assertEqual(promql_parser.parse_duration("4d"), timedelta(days=4))
        self.assertEqual(promql_parser.parse_duration("4d1h"), timedelta(days=4, hours=1))

    def test_parse_duration_keeps_milliseconds(self) -> None:
        self.assertEqual(promql_parser.parse_duration("1500ms"), timedelta(milliseconds=1500))
        self.assertEqual(promql_parser.parse_duration("1ms"), timedelta(milliseconds=1))

    def test_display_duration_round_trip(self) -> None:
        self.assertEqual(promql_parser.display_duration(timedelta(hours=1)), "1h")
        self.assertEqual(
            promql_parser.display_duration(promql_parser.parse_duration("4d1h")),
            "4d1h",
        )
        self.assertEqual(promql_parser.display_duration(timedelta(milliseconds=1500)), "1s500ms")

    def test_negative_offset_is_a_signed_timedelta(self) -> None:
        expr = promql_parser.parse("http_requests_total offset -5m")

        self.assertIsInstance(expr, promql_parser.VectorSelector)
        self.assertEqual(expr.offset, timedelta(minutes=-5))
        self.assertIn("offset -5m", str(expr))

    def test_matrix_and_subquery_durations(self) -> None:
        matrix = promql_parser.parse("http_requests_total[5m] offset -30s")
        self.assertIsInstance(matrix, promql_parser.MatrixSelector)
        self.assertEqual(matrix.range, timedelta(minutes=5))
        self.assertEqual(matrix.vector_selector.offset, timedelta(seconds=-30))

        subquery = promql_parser.parse("http_requests_total[5m:30s] offset -2m")
        self.assertIsInstance(subquery, promql_parser.SubqueryExpr)
        self.assertEqual(subquery.range, timedelta(minutes=5))
        self.assertEqual(subquery.step, timedelta(seconds=30))
        self.assertEqual(subquery.offset, timedelta(minutes=-2))

    def test_timedelta_round_trip_keeps_sign_and_microseconds(self) -> None:
        expr = promql_parser.parse("http_requests_total")
        expr.offset = timedelta(microseconds=-1)
        self.assertEqual(expr.offset, timedelta(microseconds=-1))

        expr.offset = timedelta(seconds=-90, microseconds=-500)
        self.assertEqual(expr.offset, timedelta(seconds=-90, microseconds=-500))


if __name__ == "__main__":
    unittest.main()
