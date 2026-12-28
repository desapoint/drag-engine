"""Test the report validator, not the production game."""
import copy
import unittest
from dollar_economy_guard import validate, summarize, balance_findings


def matrix():
    rows = []
    for d in range(3):
        for p in (18, 22):
            for i, model in enumerate((1, 8, 25, 39, 49, 59)):
                for meta in ("false", "true"):
                    ix = i*2 + (meta == "true")
                    limit = ((11, 7), (7, 3), (3, 1))[d][p == 22]
                    rows.append(dict(seed="450", model=str(model), difficulty=str(d),
                                     policy=str(p), meta=meta, assists="3", opening_mode="0",
                                     outcome="won" if ix < limit else "lost",
                                     start_cash="4000", final_cash="3000", cash_earned="12000",
                                     cash_spent="13000", parts_spent="2000", service_spent="2000",
                                     fuel_spent="200", vehicles_spent="8000", jobs_earned="2000",
                                     races="50", race_wins="45", jobs="8", part_fits="3",
                                     services="4", fleet_buys="2", prize_claims="0",
                                     highest_vehicle_class="3"))
    return rows


class DollarReport(unittest.TestCase):
    def test_matched_and_balanced_fixture(self):
        rows = matrix()
        validate(rows, (450,))
        self.assertEqual(balance_findings(summarize(rows)), [])
        self.assertEqual(summarize(rows)["0/18"]["outcomes"]["won"], 11)

    def test_missing_and_duplicate(self):
        rows = matrix()
        for fixture in (rows[:-1], rows[:-1] + [rows[0]]):
            with self.assertRaises(ValueError):
                validate(fixture, (450,))

    def test_invalid_actual_actions(self):
        for column, value in (
            ("final_cash", "3001"), ("outcome", "blocked_route"), ("highest_vehicle_class", "1"),
            ("assists", "0"), ("parts_spent", "99999"), ("jobs_earned", "99999"),
            ("fleet_buys", "0"), ("start_cash", "10000"), ("race_wins", "51"),
        ):
            rows = copy.deepcopy(matrix())
            rows[0][column] = value
            with self.subTest(column=column), self.assertRaises(ValueError):
                validate(rows, (450,))

    def test_censor_kept_distinct(self):
        rows = matrix()
        for r in rows:
            if r["difficulty"] == "2" and r["policy"] == "18":
                r["outcome"] = "censored"
        validate(rows, (450,))
        summary = summarize(rows)
        self.assertEqual(summary["2/18"]["terminal_loss_fraction"], 0)
        self.assertEqual(summary["2/18"]["unresolved_fraction"], 1)
        self.assertIn("Too many censored attempts", balance_findings(summary))


if __name__ == "__main__":
    unittest.main()
