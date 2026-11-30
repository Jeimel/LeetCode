use std::collections::HashMap;

struct Cashier {
    total: i32,
    n: i32,
    discount: f64,
    prices: HashMap<i32, i32>,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let prices: HashMap<i32, i32> = products
            .iter()
            .zip(prices.iter())
            .map(|(&product, &price)| (product, price))
            .collect();

        Self {
            total: 0,
            n,
            discount: (100f64 - discount as f64) / 100f64,
            prices,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut bill = 0f64;

        for (product, amount) in product.iter().zip(amount.iter()) {
            bill += (amount * self.prices[product]) as f64;
        }

        self.total = (self.total + 1) % self.n;

        if self.total == 0 {
            bill *= self.discount;
        }

        bill
    }
}
