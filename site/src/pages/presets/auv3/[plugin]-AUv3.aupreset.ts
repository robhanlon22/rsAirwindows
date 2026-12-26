import { readFileSync } from 'node:fs';
import { effects, type Entry } from '../../../lib/manual';

// The suite stores identical controls in both AU formats. The OS uses
// the four-character subtype in the property list to choose a component.
export function getStaticPaths() {
  return effects
    .filter((e) => e.auStart)
    .map((e) => ({
      params: { plugin: e.plugin },
      props: e,
    }));
}

export function GET({ props }: { props: Entry }) {
  const xml = readFileSync('public/presets/' + props.plugin + '.aupreset', 'utf8');
  const body = xml.replace(
    /(<key>subtype<\/key>\s*<integer>)(\d+)(<\/integer>)/,
    (_, open, value, end) => {
      if (Number(value) !== props.auSubtype)
        throw new Error('Wrong AUv2 identity for ' + props.plugin);
      return open + props.auv3Subtype + end;
    }
  );
  if (body === xml) throw new Error('Missing AUv3 identity for ' + props.plugin);
  return new Response(body, { headers: { 'Content-Type': 'application/octet-stream' } });
}
