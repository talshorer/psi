use std::{
    borrow::Cow,
    fs,
    path::{Path, PathBuf},
};

use clap::{Parser, ValueEnum};
use psi_layout_gen::{
    LayoutGenerator, LayoutGeneratorBalance, LayoutGeneratorBalancedWeights, LayoutGeneratorConfig,
    LayoutGeneratorUnbalancedWeights, WeightedOption,
};
use psi_render::PsiRenderTextureConfig;
use psi_topology::layout::ValidatedLayoutData;
use rand::Rng as _;

#[derive(Default, Clone, ValueEnum)]
#[value(rename_all = "snake")]
enum OutputFormat {
    #[default]
    Svg,
    Json5,
}

#[derive(Parser)]
struct Args {
    #[arg(long, short, default_value_t = false)]
    /// Produce a balanced board
    unbalanced: bool,
    #[arg(long, short)]
    /// Seed to use
    seed: Option<u64>,
    #[arg(long, short)]
    /// Output format
    out: Option<OutputFormat>,
    #[arg(long, short)]
    /// Texture directory to use
    textures: Option<PathBuf>,
    /// Use linear edges. Cubic edges are used when omitted.
    #[arg(long, short)]
    linear: bool,
}

fn texture(path: &Path, terrain: &str) -> Option<Vec<u8>> {
    std::fs::read(path.join(terrain)).ok()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let generated = LayoutGenerator::new(
        args.seed.unwrap_or_else(|| rand::rng().next_u64()),
        &LayoutGeneratorConfig {
            balance: if args.unbalanced {
                LayoutGeneratorBalance::Unbalanced(LayoutGeneratorUnbalancedWeights {
                    coastal_count: &[
                        WeightedOption {
                            value: 2,
                            weight: 1,
                        },
                        WeightedOption {
                            value: 3,
                            weight: 10,
                        },
                        WeightedOption {
                            value: 4,
                            weight: 3,
                        },
                    ],
                    edge_land_count: &[
                        WeightedOption {
                            value: 2,
                            weight: 15,
                        },
                        WeightedOption {
                            value: 3,
                            weight: 6,
                        },
                        WeightedOption {
                            value: 4,
                            weight: 1,
                        },
                    ],
                    land_count: &[
                        WeightedOption {
                            value: 7,
                            weight: 5,
                        },
                        WeightedOption {
                            value: 8,
                            weight: 40,
                        },
                        WeightedOption {
                            value: 9,
                            weight: 5,
                        },
                        WeightedOption {
                            value: 10,
                            weight: 5,
                        },
                        WeightedOption {
                            value: 11,
                            weight: 5,
                        },
                    ],
                    terrain: &[
                        WeightedOption {
                            value: 'J',
                            weight: 1,
                        },
                        WeightedOption {
                            value: 'M',
                            weight: 1,
                        },
                        WeightedOption {
                            value: 'S',
                            weight: 1,
                        },
                        WeightedOption {
                            value: 'W',
                            weight: 1,
                        },
                    ],
                })
            } else {
                LayoutGeneratorBalance::Balanced(LayoutGeneratorBalancedWeights {
                    envelope_count: &[
                        WeightedOption {
                            value: 5,
                            weight: 1,
                        },
                        WeightedOption {
                            value: 6,
                            weight: 6,
                        },
                        WeightedOption {
                            value: 7,
                            weight: 1,
                        },
                    ],
                    edge_clock3_count: &[
                        WeightedOption {
                            value: 2,
                            weight: 4,
                        },
                        WeightedOption {
                            value: 3,
                            weight: 11,
                        },
                        WeightedOption {
                            value: 4,
                            weight: 1,
                        },
                    ],
                    edge_clock6_count: &[
                        WeightedOption {
                            value: 2,
                            weight: 5,
                        },
                        WeightedOption {
                            value: 3,
                            weight: 3,
                        },
                    ],
                })
            },
            dist_step: 0.2,
        },
    )
    .generate_layout();
    let data = generated.data();
    let validated = ValidatedLayoutData::validate(&data).ok_or("Generated invalid layout")?;

    match args.out.unwrap_or_default() {
        OutputFormat::Svg => {
            let layout = validated.layout();
            let textures = args
                .textures
                .as_ref()
                .map(|path| PsiRenderTextureConfig {
                    jungle: texture(path, "jungle.png").map(Cow::Owned),
                    mountain: texture(path, "mountain.png").map(Cow::Owned),
                    sands: texture(path, "sands.png").map(Cow::Owned),
                    wetlands: texture(path, "wetlands.png").map(Cow::Owned),
                    ocean: texture(path, "ocean.png").map(Cow::Owned),
                })
                .unwrap_or_default();

            let svg = psi_render::from_layout(
                &layout,
                700.0,
                std::f64::consts::FRAC_PI_3,
                &psi_render::PsiRenderAlgo::ForceOnly(
                    std::env::var("PLG_CONFIG")
                        .ok()
                        .map(fs::read_to_string)
                        .transpose()?
                        .map(|data| json5::from_str(&data))
                        .transpose()?
                        .unwrap_or_default(),
                ),
                textures,
                args.linear,
            )?;
            print!("{}", svg);
        }
        OutputFormat::Json5 => {
            let mut out = json5::to_string(&generated)?;
            out.retain(|c| !c.is_whitespace());
            println!("{out}");
        }
    }

    Ok(())
}
