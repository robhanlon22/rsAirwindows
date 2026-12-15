export const build = (names: string[]) => 'cargo xtask package both ' + names.join(' ');
