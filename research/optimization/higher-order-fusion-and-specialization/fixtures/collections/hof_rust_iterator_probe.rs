#[unsafe(no_mangle)]
pub fn pipeline(xs: &[i64], threshold: i64, factor: i64) -> i64 {
    xs.iter().copied().filter(|x| *x > threshold)
        .map(|x| x.wrapping_mul(factor)).fold(0i64, i64::wrapping_add)
}
#[unsafe(no_mangle)]
pub fn manual(xs: &[i64], threshold: i64, factor: i64) -> i64 {
    let mut acc = 0i64;
    for &x in xs {
        if x > threshold { acc = acc.wrapping_add(x.wrapping_mul(factor)); }
    }
    acc
}
#[unsafe(no_mangle)]
pub fn dynamic(xs: &[i64], predicate: &mut dyn FnMut(&i64)->bool, mapper: &mut dyn FnMut(i64)->i64) -> i64 {
    xs.iter().copied().filter(predicate).map(mapper).fold(0i64, i64::wrapping_add)
}
#[unsafe(no_mangle)]
pub fn early(xs: &[i64], threshold: i64, factor: i64, stop: i64) -> Option<i64> {
    xs.iter().copied().filter(|x| *x > threshold).map(|x| x.wrapping_mul(factor)).find(|x| *x == stop)
}
#[unsafe(no_mangle)]
pub fn pair_fold(xs: &[i64]) -> (i64,i64) {
    xs.iter().copied().fold((0i64,0i64), |(a,b),x| (a.wrapping_add(x), b.wrapping_add(1)))
}
#[unsafe(no_mangle)]
pub fn capture_field(x: i64, y: i64) -> i64 {
    let pair = (x,y);
    let f = move |v: i64| v.wrapping_add(pair.0);
    f(3)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn differential() {
        let inputs = [vec![], vec![1], vec![-2,0,5,8], vec![i64::MIN,i64::MAX,5]];
        for xs in inputs {
            for t in [-1,0,5,i64::MIN] {
                for f in [0,1,-3,i64::MAX] {
                    assert_eq!(pipeline(&xs,t,f), manual(&xs,t,f));
                    let mut p = |x:&i64| *x > t;
                    let mut m = |x:i64| x.wrapping_mul(f);
                    assert_eq!(dynamic(&xs,&mut p,&mut m),manual(&xs,t,f));
                    assert_eq!(early(&xs,t,f,5),xs.iter().copied().find_map(|x| if x>t && x.wrapping_mul(f)==5 {Some(5)} else {None}));
                }
            }
        }
    }
    #[test]
    fn effect_order() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let found = [1,2,3,4].into_iter().filter(|x| {log.borrow_mut().push(('p',*x)); *x%2==0})
          .map(|x| {log.borrow_mut().push(('m',x)); x*10})
          .find(|x| {log.borrow_mut().push(('f',*x)); *x==20});
        assert_eq!(found,Some(20));
        assert_eq!(*log.borrow(),vec![('p',1),('p',2),('m',2),('f',20)]);
    }
}
