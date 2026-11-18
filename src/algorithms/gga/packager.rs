use crate::algorithms::ffd::FFD3DPackager;
use crate::algorithms::gga::*;
use crate::domain::geometry::{DEFAULT_ORIENTATION, Orientation};
use crate::domain::models::Payload;
use crate::domain::packing::{Container, ContainerCollection, Package, PackingResult};
use crate::domain::traits::{Placeable, Volume};
use crate::random::rng;
use crate::sorted;
use rand::prelude::{IteratorRandom, SliceRandom};
use rand::{Rng, RngExt};
use std::collections::VecDeque;

pub struct Packager<'a> {
    packages: &'a Vec<Package>,
    containers: Vec<Container>,
    num_packages: usize,
    fragility_map: [Vec<bool>; 6],
    population: Population,
}

impl<'a> Packager<'a> {
    pub fn new(payload: &'a Payload) -> Self {
        let size = payload.cart.size;

        let fragility_map = {
            let mut map: [Vec<bool>; 6] = [
                vec![false; size],
                vec![false; size],
                vec![false; size],
                vec![false; size],
                vec![false; size],
                vec![false; size],
            ];

            for (i, p) in payload.cart.products.iter().enumerate() {
                for &o in p.allowed_orientations {
                    map[o][i] = true;
                }
            }

            map
        };

        Self {
            packages: &payload.cart.products,
            containers: sorted!(payload.containers.clone(); Volume::asc),
            num_packages: size,
            fragility_map,
            population: Population::default(),
        }
    }

    pub fn run(&mut self) -> PackingResult {
        if self.packages.len() == 0 {
            return PackingResult::default();
        }

        let rng = &mut rng();

        self.init(rng);

        for _ in 0..MAX_ITERATIONS {
            self.iter(rng);
            if self.population.converged() {
                break;
            }
        }

        self.population.most_fit().phenotype.to_owned()
    }

    pub fn init(&mut self, rng: &mut impl Rng) -> &Individual {
        self.generate_and_merge(rng, |packager, rng| packager.random_genotype(rng))
    }

    #[inline]
    pub fn iter(&mut self, rng: &mut impl Rng) -> &Individual {
        self.generate_and_merge(rng, |packager, rng| packager.offspring(rng))
    }

    fn generate_and_merge<R, F>(&mut self, rng: &mut R, mut f: F) -> &Individual
    where
        R: Rng,
        F: FnMut(&Self, &mut R) -> Genotype,
    {
        let genotypes: Vec<Genotype> = (0..POPULATION_SIZE).map(|_| f(self, rng)).collect();

        let phenotypes: Vec<Phenotype> = genotypes
            .iter()
            .map(|genotype| {
                let collection = ContainerCollection::from(&self.containers);
                let queue: VecDeque<Package> = genotype
                    .zip()
                    .map(|(&i, o)| self.packages[i].oriented_to(o))
                    .collect();

                FFD3DPackager::direct(collection, queue).run()
            })
            .collect();

        self.population.merge(
            genotypes
                .into_iter()
                .zip(phenotypes)
                .map(Into::into)
                .collect(),
        );

        self.population.most_fit()
    }

    fn random_genotype(&self, rng: &mut impl Rng) -> Genotype {
        let s: Chromosome<usize> = Chromosome({
            let mut seq: Vec<usize> = (0..self.num_packages).collect();
            seq.shuffle(rng);
            seq
        });
        let r: Chromosome<Orientation> = Chromosome(
            s.iter()
                .map(|&position| {
                    self.packages[position]
                        .allowed_orientations
                        .iter()
                        .copied()
                        .choose(rng)
                        .unwrap()
                })
                .collect(),
        );

        Genotype {
            priority_sequence: s,
            orientation_sequence: r,
        }
    }

    fn orientation_crossover(
        &self,
        rng: &mut impl Rng,
        sequence: &Chromosome<usize>,
        parent_a: &Chromosome<Orientation>,
        parent_b: &Chromosome<Orientation>,
    ) -> Chromosome<Orientation> {
        let mut seq: Vec<Orientation> = sequence
            .iter()
            .zip(parent_a.iter().zip(parent_b.iter()))
            .map(|(&position, (&allele_a, &allele_b))| {
                let idx = rng.random::<bool>() as usize;
                let options = [allele_a, allele_b];
                let mut new_orientation = options[idx];

                if !self.fragility_map[new_orientation][position] {
                    new_orientation = options[1 - idx];

                    if !self.fragility_map[new_orientation][position] {
                        new_orientation = DEFAULT_ORIENTATION;
                    }
                }

                new_orientation
            })
            .collect();

        if rng.random::<f32>() <= MUTATION_PROBABILITY {
            let i = rng.random_range(0..self.num_packages);
            seq[i] = *self.packages[i]
                .allowed_orientations
                .iter()
                .choose(rng)
                .unwrap();
        }

        Chromosome(seq)
    }

    fn priority_crossover(
        &self,
        rng: &mut impl Rng,
        parent_a: &Chromosome<usize>,
        parent_b: &Chromosome<usize>,
    ) -> Chromosome<usize> {
        let [start, end] = sorted![
            rng.random_range(0..self.num_packages),
            rng.random_range(0..self.num_packages),
        ];

        let selected = &parent_a[start..end];

        let rest: Vec<usize> = parent_b
            .iter()
            .copied()
            .filter(|allele| !selected.contains(allele))
            .collect();

        let mut seq = Vec::with_capacity(self.num_packages);
        seq.extend_from_slice(&rest[..start]);
        seq.extend_from_slice(selected);
        seq.extend_from_slice(&rest[start..]);

        if rng.random::<f32>() <= MUTATION_PROBABILITY {
            let [i, j] = [
                rng.random_range(0..self.num_packages),
                rng.random_range(0..self.num_packages),
            ];
            let temp = seq[i];
            seq[i] = seq[j];
            seq[j] = temp;
        }

        Chromosome(seq)
    }

    fn offspring(&self, rng: &mut impl Rng) -> Genotype {
        let [parent_a, parent_b] = self.bin_tournament(rng);
        let s = self.priority_crossover(
            rng,
            &parent_a.priority_sequence,
            &parent_b.priority_sequence,
        );
        let r = self.orientation_crossover(
            rng,
            &s,
            &parent_a.orientation_sequence,
            &parent_b.orientation_sequence,
        );

        Genotype {
            priority_sequence: s,
            orientation_sequence: r,
        }
    }

    fn bin_tournament(&self, rng: &mut impl Rng) -> [&Genotype; 2] {
        let [parent_a, parent_b] = self.population.sample_2(rng);
        if parent_a > parent_b {
            [&parent_a.genotype, &parent_b.genotype]
        } else {
            [&parent_b.genotype, &parent_a.genotype]
        }
    }
}
