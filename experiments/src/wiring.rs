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
