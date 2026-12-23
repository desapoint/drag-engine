import json
import unittest
from balance import assert_matching_profiles, compare, rate_stats, progression_summary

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

    def test_progression_censoring_and_xp_carry(self):
        def row(career,attempt,start,end,clear):
            return dict(career=str(career),difficulty="0",assists="3",policy="3",meta="true",outcome="win" if clear else "lost",
                        attempt=str(attempt),start_xp=start,end_xp=end,first_clear=str(clear).lower(),
                        cumulative_race_ticks=str(attempt*1200),cumulative_actions=str(attempt*5),
                        cumulative_days=str(attempt*2))
        rows=[row(0,1,"0","5",False),row(0,2,"5","10",True),
              row(1,1,"0","5",False),row(1,2,"5","10",False)]
        result=progression_summary(rows,2,2)["0/3/3/true"]
        self.assertEqual((result["cleared"],result["censored"],result["median_attempts_to_first_clear"]),(1,1,2))
        self.assertEqual(result["median_race_seconds_to_first_clear"],20)
        rows[1]["start_xp"]="0"
        with self.assertRaisesRegex(ValueError,"XP carry"):
            progression_summary(rows,2,2)

if __name__=="__main__":
    unittest.main()
