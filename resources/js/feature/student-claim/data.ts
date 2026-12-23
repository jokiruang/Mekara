export const proofs = [
    ...[1, 2, 3, 4, 5].map((number) => ({ kind: `group_${number}`, label: `Bukti share grup ${number}` })),
    { kind: 'ig_story', label: 'Bukti Instagram Story' },
];
