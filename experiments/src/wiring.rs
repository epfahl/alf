//! For wiring creatures by hand.

use alf_core::{Action, Connection, Genome, InputGene, NeuronGene, Sense};

pub struct Builder {
    pub genome: Genome,
    next: u32,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            genome: Genome {
                inputs: vec![],
                neurons: vec![],
                connections: vec![],
                learning_rate: 0.0,
                activation: Default::default(),
            },
            next: 0,
        }
    }
}

impl Builder {
    pub fn input(&mut self, sense: Sense) -> u32 {
        let id = self.next;
        self.next += 1;
        self.genome.inputs.push(InputGene { id, sense });
        id
    }

    pub fn neuron(&mut self, action: Option<Action>, bias: f64) -> u32 {
        self.adapting(action, bias, 0.0)
    }

    pub fn adapting(&mut self, action: Option<Action>, bias: f64, rate: f64) -> u32 {
        let id = self.next;
        self.next += 1;
        self.genome.neurons.push(NeuronGene { id, action, bias, rate });
        id
    }

    pub fn connect(&mut self, from: u32, to: u32, weight: impl Into<f64>) {
        self.genome.connections.push(Connection(from, to, weight.into()));
    }
}

/// What a creature eats where the ground decides which food is good. See `ground-and-food`.
#[derive(Clone, Copy, PartialEq)]
pub enum Diet {
    /// Both foods on both grounds.
    Everything,
    /// Food A where it is good.
    GoodA,
    /// Food B where it is good.
    GoodB,
    /// Food A everywhere, and food B where it is good. No single neuron can do better.
    AllButBadB,
    /// Only good food. A neuron that responds to good B sends a signal, and the creature eats on the
    /// next tick. `stand_in`: "turn right" sends it. Otherwise a hidden neuron does.
    Good { hold: Hold, stand_in: bool },
}

/// How a creature stays on good B for the tick until the signal arrives.
#[derive(Clone, Copy, PartialEq)]
pub enum Hold {
    /// Its neuron for moving gets less from B and from the second ground. Together they stop it.
    Pausing,
    /// It turns right.
    Turning,
}

/// The ground is sensed as 0 where A is good, and as 1 where B is. Drives are 4 times the totals here, so
/// that at 1 or more above the others, an action is picked at least 98% of the time.
pub fn wire(diet: Diet) -> Genome {
    let mut b = Builder::default();
    let (food_a, food_b) = (b.input(Sense::FoodHere), b.input(Sense::FoodBHere));
    let ground = b.input(Sense::GroundHere);
    let smells = [b.input(Sense::Smell), b.input(Sense::SmellB)];
    // Goes straight on, and turns if the smell gets weaker.
    let onward = b.neuron(Some(Action::MoveForward), 3.0);
    let turn = b.adapting(Some(Action::TurnLeft), 0.0, 0.2);
    for smell in smells {
        b.connect(smell, turn, -20);
    }
    let from_both = |b: &mut Builder, neuron: u32, on_b: f64, on_ground: f64| {
        b.connect(food_b, neuron, on_b);
        b.connect(ground, neuron, on_ground);
    };
    let eat = |b: &mut Builder, bias: f64, on_a: f64, on_b: f64, on_ground: f64| {
        let neuron = b.neuron(Some(Action::Eat), bias);
        b.connect(food_a, neuron, on_a);
        from_both(b, neuron, on_b, on_ground);
        neuron
    };
    match diet {
        Diet::Everything => {
            eat(&mut b, -6.0, 12.0, 12.0, 0.0);
        }
        Diet::GoodA => {
            eat(&mut b, -6.0, 12.0, 0.0, -12.0);
        }
        Diet::GoodB => {
            eat(&mut b, -18.0, 0.0, 12.0, 12.0);
        }
        Diet::AllButBadB => {
            eat(&mut b, -24.0, 36.0, 18.0, 12.0);
        }
        Diet::Good { hold, stand_in } => {
            // Eats good A at once, and good B with the signal, but only while the food is still there.
            let eat = eat(&mut b, -12.0, 24.0, 8.0, -18.0);
            let right = Some(Action::TurnRight);
            if hold == Hold::Pausing {
                from_both(&mut b, onward, -2.0, -2.0);
            }
            if stand_in && hold == Hold::Pausing {
                // A total of -0.25 on good B: an output of 0.27, but too weak to turn often.
                let sender = b.neuron(right, -8.25);
                from_both(&mut b, sender, 4.0, 4.0);
                b.connect(sender, eat, 104);
            } else {
                let sender = b.neuron(if stand_in { right } else { None }, -18.0);
                from_both(&mut b, sender, 12.0, 12.0);
                b.connect(sender, eat, 28);
                if hold == Hold::Turning && !stand_in {
                    let turning = b.neuron(right, -18.0);
                    from_both(&mut b, turning, 12.0, 12.0);
                }
            }
        }
    }
    b.genome
}
