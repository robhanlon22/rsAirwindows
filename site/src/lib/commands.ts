export const build = (names: string[]) => 'cargo xtask package all ' + names.join(' ');
