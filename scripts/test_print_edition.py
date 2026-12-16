import unittest
from print_edition import geometry,family
class Geometry(unittest.TestCase):
    def test_boundaries(self):
        for n,m in [(24,27),(150,27),(152,36),(300,36),(302,45),(500,45),(502,54),(700,54),(702,63),(828,63)]:
            self.assertEqual(geometry("6x9","white",n)["inside"],m)
        for t,p,n in [("letter","white",592),("letter","cream",552),("8x10","cream",778),("6x9","white",23),("6x9","white",25)]:
            with self.assertRaises(ValueError):geometry(t,p,n)
    def test_cover(self):
        g=geometry("6x9","cream",100)
        self.assertAlmostEqual(g["spine"],18)
        self.assertEqual(g["cover"],[900,666])
    def test_family(self):
        self.assertEqual(family({"schema":"puzzlefoundry-physical-v1","puzzle":{"name":"king-path-premium"}}),"king-path")
        with self.assertRaises(ValueError):family({})
if __name__=="__main__":unittest.main()
