import json
import unittest
from balance import assert_matching_profiles, compare, rate_stats

class BalanceReportTests(unittest.TestCase):
    def metadata(self):
        return dict(seed_counts=[2,2,8],ranks="1,3,5,7",difficulties="0,1,2",
                    assists="0,3",policies="0,1,2,3,4,5,6,7,8,9",driver_xp=0)
    def test_json_roundtrip_keeps_comparable_configuration(self):
        actual=self.metadata()
        assert_matching_profiles(actual,json.loads(json.dumps(actual)))
        other=self.metadata();other["driver_xp"]=300
        with self.assertRaisesRegex(ValueError,"driver_xp"):
            assert_matching_profiles(actual,other)
    def test_zero_or_full_win_rate_are_valid_measured_results(self):
        rows=[{"seed":str(x),"outcome":"loss"} for x in range(4)]
        low=rate_stats(rows,"outcome","win",["seed"])
        self.assertEqual(low["win_pct"],0)
        self.assertEqual(low["all_losing_seeds"],4)
        for row in rows: row["outcome"]="win"
        high=rate_stats(rows,"outcome","win",["seed"])
        self.assertEqual(high["win_pct"],100)
        prior={"campaign":{"0/0/0":low},"trees":{},"specialists":{}}
        current={"campaign":{"0/0/0":high},"trees":{},"specialists":{}}
        self.assertEqual(compare(prior,prior,15),[])
        self.assertIn("+100.0",compare(current,prior,15)[0])
        self.assertIn("-100.0",compare(prior,current,15)[0])

if __name__=="__main__":
    unittest.main()
