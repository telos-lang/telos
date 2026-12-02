import unittest
from orthogonal import route_cards

class OrthogonalTests(unittest.TestCase):
    def test_skipped_rank_and_same_rank(self):
        cards={"a":(140,100,150,60),"b":(140,240,150,60),"c":(140,380,150,60),"d":(370,240,150,60)}
        edges=[("a","c","long"),("c","a","reverse"),("b","d","same rank")]
        routes=route_cards(cards,edges,570,490)
        self.assertEqual(routes,route_cards(cards,edges,570,490))
        self.assertGreater(len(routes[0][0]),2)
        for (src,dst,_),(points,_) in zip(edges,routes):
            for a,b in zip(points,points[1:]):
                self.assertTrue(a[0]==b[0] or a[1]==b[1])
                for id,(x,y,w,h) in cards.items():
                    if id in (src,dst):continue
                    if a[0]==b[0]:
                        self.assertFalse(x<a[0]<x+w and min(a[1],b[1])<y+h and max(a[1],b[1])>y)
                    else:
                        self.assertFalse(y<a[1]<y+h and min(a[0],b[0])<x+w and max(a[0],b[0])>x)
    def test_loop_avoids_own_card(self):
        cards={"a":(140,100,150,60)}
        points,_=route_cards(cards,[("a","a","loop")],400,240)[0]
        self.assertGreaterEqual(len(points),4)
        self.assertNotEqual(points[0],points[-1])
