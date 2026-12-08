module IASRProbe (pair, consume, recur, consumeRec, lazyPair, opaquePair, consumeOpaque) where
data P = P !Int !Int
{-# NOINLINE pair #-}
pair :: Int -> P
pair x = P (x+1) (x+2)
consume :: Int -> Int
consume x = case pair x of P a b -> a+b
{-# NOINLINE recur #-}
recur :: Int -> Int -> P
recur x n | n <= 0 = P x n
          | otherwise = recur (x+1) (n-1)
consumeRec :: Int -> Int -> Int
consumeRec x n = case recur x n of P a b -> a+b
{-# NOINLINE lazyPair #-}
lazyPair :: Int -> (Int,Int)
lazyPair x = (error "must remain lazy", x)
{-# OPAQUE opaquePair #-}
opaquePair :: Int -> P
opaquePair x = P (x+1) (x+2)
consumeOpaque :: Int -> Int
consumeOpaque x = case opaquePair x of P a b -> a+b
