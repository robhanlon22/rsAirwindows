//! Nikola · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Nikola",
    "rsniko",
    &[
        Parameter::new("Voltage", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    framenumber_l: i32,
    was_negative_l: bool,
    outlevel_l: f64,
    framenumber_r: i32,
    was_negative_r: bool,
    outlevel_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_voltage, control_dry_wet] = params;
        let decay = f64::powf(f64::from(control_voltage), 3.0) * 32767.0;
        let highs_boost: i32 = 16 - (f64::powf(f64::from(control_voltage), 2.0) * 16.0) as i32;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > self.outlevel_l {
                self.outlevel_l = bridgerectifier;
            } else {
                self.outlevel_l = (self.outlevel_l * decay + bridgerectifier) / (decay + 1.0);
            }
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > self.outlevel_r {
                self.outlevel_r = bridgerectifier;
            } else {
                self.outlevel_r = (self.outlevel_r * decay + bridgerectifier) / (decay + 1.0);
            }
            self.framenumber_l = i32::wrapping_add(self.framenumber_l, 1);
            self.framenumber_r = i32::wrapping_add(self.framenumber_r, 1);
            if input_sample_l > 0.0 {
                if self.was_negative_l {
                    self.framenumber_l = highs_boost;
                }
                self.was_negative_l = false;
            } else {
                self.was_negative_l = true;
            }
            if input_sample_r > 0.0 {
                if self.was_negative_r {
                    self.framenumber_r = highs_boost;
                }
                self.was_negative_r = false;
            } else {
                self.was_negative_r = true;
            }
            if self.framenumber_l > 0 && self.framenumber_l < 469 {
                match self.framenumber_l {
                    0 => {
                        input_sample_l = 0.0;
                    }
                    1 => {
                        input_sample_l = 0.04339791653981139;
                    }
                    2 => {
                        input_sample_l = 0.08301153790429396;
                    }
                    3 => {
                        input_sample_l = 0.11511748672475355;
                    }
                    4 => {
                        input_sample_l = 0.12927831354747155;
                    }
                    5 => {
                        input_sample_l = 0.12686735129886775;
                    }
                    6 => {
                        input_sample_l = 0.11594148648060548;
                    }
                    7 => {
                        input_sample_l = 0.11716222685964538;
                    }
                    8 => {
                        input_sample_l = 0.1524727383880123;
                    }
                    9 => {
                        input_sample_l = 0.2268170196008179;
                    }
                    10 => {
                        input_sample_l = 0.3626874504077273;
                    }
                    11 => {
                        input_sample_l = 0.5484259601889095;
                    }
                    12 => {
                        input_sample_l = 0.7619671897415082;
                    }
                    13 => {
                        input_sample_l = 0.9636671184044924;
                    }
                    14 => {
                        input_sample_l = 0.9707475318158514;
                    }
                    15 => {
                        input_sample_l = 0.9781331303219702;
                    }
                    16 => {
                        input_sample_l = 0.982344684629658;
                    }
                    17 => {
                        input_sample_l = 0.7796376451539659;
                    }
                    18 => {
                        input_sample_l = 0.4207650084310435;
                    }
                    19 => {
                        input_sample_l = -0.006744709806817921;
                    }
                    20 => {
                        input_sample_l = -0.42799813360209976;
                    }
                    21 => {
                        input_sample_l = -0.7766774689471115;
                    }
                    22 => {
                        input_sample_l = -0.9706560954997406;
                    }
                    23 => {
                        input_sample_l = -0.9767904351173438;
                    }
                    24 => {
                        input_sample_l = -0.9829246555220192;
                    }
                    25 => {
                        input_sample_l = -0.9132498254719689;
                    }
                    26 => {
                        input_sample_l = -0.7075214535581531;
                    }
                    27 => {
                        input_sample_l = -0.49825281533219407;
                    }
                    28 => {
                        input_sample_l = -0.31993042256660675;
                    }
                    29 => {
                        input_sample_l = -0.20496552838953835;
                    }
                    30 => {
                        input_sample_l = -0.15253389461928168;
                    }
                    31 => {
                        input_sample_l = -0.14597229586901464;
                    }
                    32 => {
                        input_sample_l = -0.16968553537064737;
                    }
                    33 => {
                        input_sample_l = -0.1984344481487473;
                    }
                    34 => {
                        input_sample_l = -0.21250371944303728;
                    }
                    35 => {
                        input_sample_l = -0.2006928178499711;
                    }
                    36 => {
                        input_sample_l = -0.16089608542863254;
                    }
                    37 => {
                        input_sample_l = -0.09897307599841312;
                    }
                    38 => {
                        input_sample_l = -0.028993060853602797;
                    }
                    39 => {
                        input_sample_l = 0.03183128223548082;
                    }
                    40 => {
                        input_sample_l = 0.08389657467909786;
                    }
                    41 => {
                        input_sample_l = 0.11502593119632556;
                    }
                    42 => {
                        input_sample_l = 0.11221822832453382;
                    }
                    43 => {
                        input_sample_l = 0.08218753814844203;
                    }
                    44 => {
                        input_sample_l = 0.023194305627918334;
                    }
                    45 => {
                        input_sample_l = -0.05743678853694274;
                    }
                    46 => {
                        input_sample_l = -0.14838325811761843;
                    }
                    47 => {
                        input_sample_l = -0.2307540265355389;
                    }
                    48 => {
                        input_sample_l = -0.29136474005829044;
                    }
                    49 => {
                        input_sample_l = -0.32316550378399006;
                    }
                    50 => {
                        input_sample_l = -0.31297220240607937;
                    }
                    51 => {
                        input_sample_l = -0.27021505535264145;
                    }
                    52 => {
                        input_sample_l = -0.1962676339759515;
                    }
                    53 => {
                        input_sample_l = -0.10916637737632383;
                    }
                    54 => {
                        input_sample_l = -0.026582098604999018;
                    }
                    55 => {
                        input_sample_l = 0.038179132206488234;
                    }
                    56 => {
                        input_sample_l = 0.07828116893551439;
                    }
                    57 => {
                        input_sample_l = 0.09006143280617694;
                    }
                    58 => {
                        input_sample_l = 0.082523241752678;
                    }
                    59 => {
                        input_sample_l = 0.0721773478273873;
                    }
                    60 => {
                        input_sample_l = 0.06042748325327311;
                    }
                    61 => {
                        input_sample_l = 0.06482226783074434;
                    }
                    62 => {
                        input_sample_l = 0.08108887180730613;
                    }
                    63 => {
                        input_sample_l = 0.10760981418073061;
                    }
                    64 => {
                        input_sample_l = 0.13632820844935453;
                    }
                    65 => {
                        input_sample_l = 0.15158770161320842;
                    }
                    66 => {
                        input_sample_l = 0.15112992397106845;
                    }
                    67 => {
                        input_sample_l = 0.12888157292428357;
                    }
                    68 => {
                        input_sample_l = 0.09479192098788415;
                    }
                    69 => {
                        input_sample_l = 0.05972555753532517;
                    }
                    70 => {
                        input_sample_l = 0.03405913342722861;
                    }
                    71 => {
                        input_sample_l = 0.030366274567705312;
                    }
                    72 => {
                        input_sample_l = 0.044954360523087246;
                    }
                    73 => {
                        input_sample_l = 0.07425260647175512;
                    }
                    74 => {
                        input_sample_l = 0.10373396347727896;
                    }
                    75 => {
                        input_sample_l = 0.11273704298562578;
                    }
                    76 => {
                        input_sample_l = 0.08649076719748527;
                    }
                    77 => {
                        input_sample_l = 0.019135343867610705;
                    }
                    78 => {
                        input_sample_l = -0.0831642496639913;
                    }
                    79 => {
                        input_sample_l = -0.19562674527695556;
                    }
                    80 => {
                        input_sample_l = -0.2837655119858395;
                    }
                    81 => {
                        input_sample_l = -0.3227992816702781;
                    }
                    82 => {
                        input_sample_l = -0.28831276989776305;
                    }
                    83 => {
                        input_sample_l = -0.1715166459392072;
                    }
                    84 => {
                        input_sample_l = 0.015076262894375438;
                    }
                    85 => {
                        input_sample_l = 0.24344984569109165;
                    }
                    86 => {
                        input_sample_l = 0.4695039025547045;
                    }
                    87 => {
                        input_sample_l = 0.6481313612021241;
                    }
                    88 => {
                        input_sample_l = 0.7445103638953826;
                    }
                    89 => {
                        input_sample_l = 0.7335539805676443;
                    }
                    90 => {
                        input_sample_l = 0.6180702717294839;
                    }
                    91 => {
                        input_sample_l = 0.4091373371077609;
                    }
                    92 => {
                        input_sample_l = 0.13504643105136266;
                    }
                    93 => {
                        input_sample_l = -0.16593175870509974;
                    }
                    94 => {
                        input_sample_l = -0.45113152142368856;
                    }
                    95 => {
                        input_sample_l = -0.6865548799093601;
                    }
                    96 => {
                        input_sample_l = -0.8422626995144507;
                    }
                    97 => {
                        input_sample_l = -0.9008897099212624;
                    }
                    98 => {
                        input_sample_l = -0.8564845633561206;
                    }
                    99 => {
                        input_sample_l = -0.7161583109527879;
                    }
                    100 => {
                        input_sample_l = -0.5008775263600574;
                    }
                    101 => {
                        input_sample_l = -0.2408252538755456;
                    }
                    102 => {
                        input_sample_l = 0.024720350314645832;
                    }
                    103 => {
                        input_sample_l = 0.264263707579577;
                    }
                    104 => {
                        input_sample_l = 0.44478343302743617;
                    }
                    105 => {
                        input_sample_l = 0.5408267321164587;
                    }
                    106 => {
                        input_sample_l = 0.5424442131186865;
                    }
                    107 => {
                        input_sample_l = 0.45149762432508317;
                    }
                    108 => {
                        input_sample_l = 0.27824142334543905;
                    }
                    109 => {
                        input_sample_l = 0.04892188596789453;
                    }
                    110 => {
                        input_sample_l = -0.2033480473873105;
                    }
                    111 => {
                        input_sample_l = -0.44563818971800906;
                    }
                    112 => {
                        input_sample_l = -0.642241408085574;
                    }
                    113 => {
                        input_sample_l = -0.7652022709582813;
                    }
                    114 => {
                        input_sample_l = -0.7915097029783015;
                    }
                    115 => {
                        input_sample_l = -0.7134726821189002;
                    }
                    116 => {
                        input_sample_l = -0.5370119184313487;
                    }
                    117 => {
                        input_sample_l = -0.28666477038605925;
                    }
                    118 => {
                        input_sample_l = 0.001312295907773064;
                    }
                    119 => {
                        input_sample_l = 0.27769209017487106;
                    }
                    120 => {
                        input_sample_l = 0.5004501480150761;
                    }
                    121 => {
                        input_sample_l = 0.6345199867629018;
                    }
                    122 => {
                        input_sample_l = 0.6662902319791254;
                    }
                    123 => {
                        input_sample_l = 0.6022919639045381;
                    }
                    124 => {
                        input_sample_l = 0.467062302583697;
                    }
                    125 => {
                        input_sample_l = 0.30106962607226784;
                    }
                    126 => {
                        input_sample_l = 0.14722343554521317;
                    }
                    127 => {
                        input_sample_l = 0.037049947355876335;
                    }
                    128 => {
                        input_sample_l = -0.013611493651844931;
                    }
                    129 => {
                        input_sample_l = -0.00317404419812625;
                    }
                    130 => {
                        input_sample_l = 0.051943218406018246;
                    }
                    131 => {
                        input_sample_l = 0.12366278859096042;
                    }
                    132 => {
                        input_sample_l = 0.190804582354503;
                    }
                    133 => {
                        input_sample_l = 0.2348740253154088;
                    }
                    134 => {
                        input_sample_l = 0.2438465863142796;
                    }
                    135 => {
                        input_sample_l = 0.2210183835874508;
                    }
                    136 => {
                        input_sample_l = 0.17716257019287698;
                    }
                    137 => {
                        input_sample_l = 0.1264706106756798;
                    }
                    138 => {
                        input_sample_l = 0.08041746459883418;
                    }
                    139 => {
                        input_sample_l = 0.04294013889767143;
                    }
                    140 => {
                        input_sample_l = 0.016022455901058993;
                    }
                    141 => {
                        input_sample_l = -0.009033717230445352;
                    }
                    142 => {
                        input_sample_l = -0.03940011101077312;
                    }
                    143 => {
                        input_sample_l = -0.0750767254399244;
                    }
                    144 => {
                        input_sample_l = -0.11740661336069835;
                    }
                    145 => {
                        input_sample_l = -0.16800701734946755;
                    }
                    146 => {
                        input_sample_l = -0.22016398453444022;
                    }
                    147 => {
                        input_sample_l = -0.26228012367595455;
                    }
                    148 => {
                        input_sample_l = -0.28758032567033914;
                    }
                    149 => {
                        input_sample_l = -0.2937146652879422;
                    }
                    150 => {
                        input_sample_l = -0.2823616605499436;
                    }
                    151 => {
                        input_sample_l = -0.25431467348979164;
                    }
                    152 => {
                        input_sample_l = -0.21976724391125227;
                    }
                    153 => {
                        input_sample_l = -0.18628784295144513;
                    }
                    154 => {
                        input_sample_l = -0.15747801236732087;
                    }
                    155 => {
                        input_sample_l = -0.1383120307776117;
                    }
                    156 => {
                        input_sample_l = -0.12991932145878485;
                    }
                    157 => {
                        input_sample_l = -0.13104850630939674;
                    }
                    158 => {
                        input_sample_l = -0.1360841795858639;
                    }
                    159 => {
                        input_sample_l = -0.142035408146611;
                    }
                    160 => {
                        input_sample_l = -0.14804755451338245;
                    }
                    161 => {
                        input_sample_l = -0.14771185090914649;
                    }
                    162 => {
                        input_sample_l = -0.1403872894219795;
                    }
                    163 => {
                        input_sample_l = -0.12677591498275712;
                    }
                    164 => {
                        input_sample_l = -0.10852548867732789;
                    }
                    165 => {
                        input_sample_l = -0.08743696020355854;
                    }
                    166 => {
                        input_sample_l = -0.06558534977996164;
                    }
                    167 => {
                        input_sample_l = -0.045076553773308596;
                    }
                    168 => {
                        input_sample_l = -0.026612617114475014;
                    }
                    169 => {
                        input_sample_l = -0.012787493895993006;
                    }
                    170 => {
                        input_sample_l = -0.005066191785638076;
                    }
                    171 => {
                        input_sample_l = -0.001739674252754382;
                    }
                    172 => {
                        input_sample_l = -0.001709155743278385;
                    }
                    173 => {
                        input_sample_l = -0.002258488913846334;
                    }
                    174 => {
                        input_sample_l = -0.001281896610614424;
                    }
                    175 => {
                        input_sample_l = 0.005188146611224708;
                    }
                    176 => {
                        input_sample_l = 0.018250307092806787;
                    }
                    177 => {
                        input_sample_l = 0.03814861369701224;
                    }
                    178 => {
                        input_sample_l = 0.06567678609607226;
                    }
                    179 => {
                        input_sample_l = 0.09769117938810389;
                    }
                    180 => {
                        input_sample_l = 0.12882053590533157;
                    }
                    181 => {
                        input_sample_l = 0.156012885487228;
                    }
                    182 => {
                        input_sample_l = 0.17749827379711294;
                    }
                    183 => {
                        input_sample_l = 0.18900399029541917;
                    }
                    184 => {
                        input_sample_l = 0.1888513977480392;
                    }
                    185 => {
                        input_sample_l = 0.1781696810055849;
                    }
                    186 => {
                        input_sample_l = 0.15680648594653157;
                    }
                    187 => {
                        input_sample_l = 0.12717253639362774;
                    }
                    188 => {
                        input_sample_l = 0.09524969863002411;
                    }
                    189 => {
                        input_sample_l = 0.0664702673424482;
                    }
                    190 => {
                        input_sample_l = 0.043977768219855336;
                    }
                    191 => {
                        input_sample_l = 0.032014393292336796;
                    }
                    192 => {
                        input_sample_l = 0.03357083727561266;
                    }
                    193 => {
                        input_sample_l = 0.04724336794671468;
                    }
                    194 => {
                        input_sample_l = 0.07016300698904385;
                    }
                    195 => {
                        input_sample_l = 0.09604317987640003;
                    }
                    196 => {
                        input_sample_l = 0.11765064222418897;
                    }
                    197 => {
                        input_sample_l = 0.12717253639362774;
                    }
                    198 => {
                        input_sample_l = 0.12042782658650471;
                    }
                    199 => {
                        input_sample_l = 0.09720288323648793;
                    }
                    200 => {
                        input_sample_l = 0.05963400200689718;
                    }
                    201 => {
                        input_sample_l = 0.0144048556859035;
                    }
                    202 => {
                        input_sample_l = -0.029817060609454722;
                    }
                    203 => {
                        input_sample_l = -0.06463927598620572;
                    }
                    204 => {
                        input_sample_l = -0.08386617538193923;
                    }
                    205 => {
                        input_sample_l = -0.08551417489364307;
                    }
                    206 => {
                        input_sample_l = -0.07184176343546869;
                    }
                    207 => {
                        input_sample_l = -0.0509362268056277;
                    }
                    208 => {
                        input_sample_l = -0.028443727683034846;
                    }
                    209 => {
                        input_sample_l = -0.01046808717581722;
                    }
                    210 => {
                        input_sample_l = -0.002105896366466348;
                    }
                    211 => {
                        input_sample_l = -0.003662340349742205;
                    }
                    212 => {
                        input_sample_l = -0.01220764221594906;
                    }
                    213 => {
                        input_sample_l = -0.022248351046479778;
                    }
                    214 => {
                        input_sample_l = -0.02984757911893072;
                    }
                    215 => {
                        input_sample_l = -0.03134310529618222;
                    }
                    216 => {
                        input_sample_l = -0.024750988036439187;
                    }
                    217 => {
                        input_sample_l = -0.013550456632892937;
                    }
                    218 => {
                        input_sample_l = -0.000854637477950463;
                    }
                    219 => {
                        input_sample_l = 0.010071227340311899;
                    }
                    220 => {
                        input_sample_l = 0.016663344600054933;
                    }
                    221 => {
                        input_sample_l = 0.016846455656910918;
                    }
                    222 => {
                        input_sample_l = 0.01190233790887173;
                    }
                    223 => {
                        input_sample_l = 0.006378368480788599;
                    }
                    224 => {
                        input_sample_l = 0.004242072817468795;
                    }
                    225 => {
                        input_sample_l = 0.007934931676992095;
                    }
                    226 => {
                        input_sample_l = 0.01995934362346263;
                    }
                    227 => {
                        input_sample_l = 0.04101747280068361;
                    }
                    228 => {
                        input_sample_l = 0.0675078966646321;
                    }
                    229 => {
                        input_sample_l = 0.0952802171395001;
                    }
                    230 => {
                        input_sample_l = 0.11923760471694082;
                    }
                    231 => {
                        input_sample_l = 0.13486331999450665;
                    }
                    232 => {
                        input_sample_l = 0.13907487430219428;
                    }
                    233 => {
                        input_sample_l = 0.13028542436017945;
                    }
                    234 => {
                        input_sample_l = 0.10922729518295846;
                    }
                    235 => {
                        input_sample_l = 0.0777317165520188;
                    }
                    236 => {
                        input_sample_l = 0.03866742835810419;
                    }
                    237 => {
                        input_sample_l = -0.002929896122318273;
                    }
                    238 => {
                        input_sample_l = -0.04236040642994485;
                    }
                    239 => {
                        input_sample_l = -0.07522931798730438;
                    }
                    240 => {
                        input_sample_l = -0.09738611350566127;
                    }
                    241 => {
                        input_sample_l = -0.10559571176763216;
                    }
                    242 => {
                        input_sample_l = -0.09860685388470115;
                    }
                    243 => {
                        input_sample_l = -0.07764028023590816;
                    }
                    244 => {
                        input_sample_l = -0.04663299775658446;
                    }
                    245 => {
                        input_sample_l = -0.011505716498001124;
                    }
                    246 => {
                        input_sample_l = 0.021668380154118472;
                    }
                    247 => {
                        input_sample_l = 0.04855566385418256;
                    }
                    248 => {
                        input_sample_l = 0.06180081617969298;
                    }
                    249 => {
                        input_sample_l = 0.06024437219641712;
                    }
                    250 => {
                        input_sample_l = 0.04666339705374309;
                    }
                    251 => {
                        input_sample_l = 0.024995016899929806;
                    }
                    252 => {
                        input_sample_l = 6.1037019257179e-05;
                    }
                    253 => {
                        input_sample_l = -0.022461980612811756;
                    }
                    254 => {
                        input_sample_l = -0.03692799253028971;
                    }
                    255 => {
                        input_sample_l = -0.03894221415570552;
                    }
                    256 => {
                        input_sample_l = -0.026917802209234988;
                    }
                    257 => {
                        input_sample_l = -0.002624711027558301;
                    }
                    258 => {
                        input_sample_l = 0.029603311830805383;
                    }
                    259 => {
                        input_sample_l = 0.06445604571703238;
                    }
                    260 => {
                        input_sample_l = 0.09653147602801598;
                    }
                    261 => {
                        input_sample_l = 0.12082456720969267;
                    }
                    262 => {
                        input_sample_l = 0.13291013538804283;
                    }
                    263 => {
                        input_sample_l = 0.12985816522751548;
                    }
                    264 => {
                        input_sample_l = 0.11130267304025392;
                    }
                    265 => {
                        input_sample_l = 0.08017331652302621;
                    }
                    266 => {
                        input_sample_l = 0.042482361255531474;
                    }
                    267 => {
                        input_sample_l = 0.006225775933408613;
                    }
                    268 => {
                        input_sample_l = -0.020295166440015958;
                    }
                    269 => {
                        input_sample_l = -0.030457949308450662;
                    }
                    270 => {
                        input_sample_l = -0.020844499610583905;
                    }
                    271 => {
                        input_sample_l = 0.007202368236640523;
                    }
                    272 => {
                        input_sample_l = 0.04800633068361461;
                    }
                    273 => {
                        input_sample_l = 0.0926555061116367;
                    }
                    274 => {
                        input_sample_l = 0.13120097964445937;
                    }
                    275 => {
                        input_sample_l = 0.1549752561650441;
                    }
                    276 => {
                        input_sample_l = 0.15885122608142338;
                    }
                    277 => {
                        input_sample_l = 0.1427982516711936;
                    }
                    278 => {
                        input_sample_l = 0.11133319154972991;
                    }
                    279 => {
                        input_sample_l = 0.07181112571367534;
                    }
                    280 => {
                        input_sample_l = 0.032472170934476755;
                    }
                    281 => {
                        input_sample_l = 0.000732444227729118;
                    }
                    282 => {
                        input_sample_l = -0.01861664841883611;
                    }
                    283 => {
                        input_sample_l = -0.02490358058381917;
                    }
                    284 => {
                        input_sample_l = -0.020722425572679917;
                    }
                    285 => {
                        input_sample_l = -0.0106817167421492;
                    }
                    286 => {
                        input_sample_l = 3.0518509781182e-05;
                    }
                    287 => {
                        input_sample_l = 0.006958220160832545;
                    }
                    288 => {
                        input_sample_l = 0.007538071840876492;
                    }
                    289 => {
                        input_sample_l = 0.001831110568865017;
                    }
                    290 => {
                        input_sample_l = -0.00817919896511743;
                    }
                    291 => {
                        input_sample_l = -0.01950168519364003;
                    }
                    292 => {
                        input_sample_l = -0.028443727683034846;
                    }
                    293 => {
                        input_sample_l = -0.03167880890041819;
                    }
                    294 => {
                        input_sample_l = -0.027467135379802936;
                    }
                    295 => {
                        input_sample_l = -0.016083612132328343;
                    }
                    296 => {
                        input_sample_l = 0.000518814661397137;
                    }
                    297 => {
                        input_sample_l = 0.019593121509750663;
                    }
                    298 => {
                        input_sample_l = 0.03778239158330027;
                    }
                    299 => {
                        input_sample_l = 0.05212632946287423;
                    }
                    300 => {
                        input_sample_l = 0.06094629791436506;
                    }
                    301 => {
                        input_sample_l = 0.06360152745170446;
                    }
                    302 => {
                        input_sample_l = 0.05993918710165715;
                    }
                    303 => {
                        input_sample_l = 0.05038677442274239;
                    }
                    304 => {
                        input_sample_l = 0.03671424375164037;
                    }
                    305 => {
                        input_sample_l = 0.02172941717307047;
                    }
                    306 => {
                        input_sample_l = 0.008453746338084048;
                    }
                    307 => {
                        input_sample_l = -0.000579970892666489;
                    }
                    308 => {
                        input_sample_l = -0.003814932897122191;
                    }
                    309 => {
                        input_sample_l = -0.000793600458998469;
                    }
                    310 => {
                        input_sample_l = 0.007507553331400495;
                    }
                    311 => {
                        input_sample_l = 0.01965415852870266;
                    }
                    312 => {
                        input_sample_l = 0.03369291131351664;
                    }
                    313 => {
                        input_sample_l = 0.04757907155095065;
                    }
                    314 => {
                        input_sample_l = 0.05954244647846919;
                    }
                    315 => {
                        input_sample_l = 0.06888122959105197;
                    }
                    316 => {
                        input_sample_l = 0.07596164300241096;
                    }
                    317 => {
                        input_sample_l = 0.08182131603473006;
                    }
                    318 => {
                        input_sample_l = 0.08786410012390515;
                    }
                    319 => {
                        input_sample_l = 0.09494451353526413;
                    }
                    320 => {
                        input_sample_l = 0.10254374160771508;
                    }
                    321 => {
                        input_sample_l = 0.10834225840815455;
                    }
                    322 => {
                        input_sample_l = 0.10925781369243445;
                    }
                    323 => {
                        input_sample_l = 0.10257426011719108;
                    }
                    324 => {
                        input_sample_l = 0.08603298955534532;
                    }
                    325 => {
                        input_sample_l = 0.05874896523209326;
                    }
                    326 => {
                        input_sample_l = 0.02255341692892239;
                    }
                    327 => {
                        input_sample_l = -0.017701093134556194;
                    }
                    328 => {
                        input_sample_l = -0.0557277520062869;
                    }
                    329 => {
                        input_sample_l = -0.08502587874202712;
                    }
                    330 => {
                        input_sample_l = -0.10007174233954902;
                    }
                    331 => {
                        input_sample_l = -0.09766078009094524;
                    }
                    332 => {
                        input_sample_l = -0.07873906578997171;
                    }
                    333 => {
                        input_sample_l = -0.04822007946226395;
                    }
                    334 => {
                        input_sample_l = -0.013458901104464944;
                    }
                    335 => {
                        input_sample_l = 0.017304233299050873;
                    }
                    336 => {
                        input_sample_l = 0.036439577166356395;
                    }
                    337 => {
                        input_sample_l = 0.03903365047181615;
                    }
                    338 => {
                        input_sample_l = 0.024567757767265847;
                    }
                    339 => {
                        input_sample_l = -0.003753895878170197;
                    }
                    340 => {
                        input_sample_l = -0.04062085138981301;
                    }
                    341 => {
                        input_sample_l = -0.07855595473311572;
                    }
                    342 => {
                        input_sample_l = -0.10913585886684783;
                    }
                    343 => {
                        input_sample_l = -0.12497520371074565;
                    }
                    344 => {
                        input_sample_l = -0.12161816766838596;
                    }
                    345 => {
                        input_sample_l = -0.09759974307199325;
                    }
                    346 => {
                        input_sample_l = -0.0541406703006074;
                    }
                    347 => {
                        input_sample_l = 0.004272591326944792;
                    }
                    348 => {
                        input_sample_l = 0.06985782189428388;
                    }
                    349 => {
                        input_sample_l = 0.1333068760112308;
                    }
                    350 => {
                        input_sample_l = 0.18546372398327585;
                    }
                    351 => {
                        input_sample_l = 0.21808848746482742;
                    }
                    352 => {
                        input_sample_l = 0.22541304895199438;
                    }
                    353 => {
                        input_sample_l = 0.20658289017944884;
                    }
                    354 => {
                        input_sample_l = 0.16638941713492233;
                    }
                    355 => {
                        input_sample_l = 0.11395778336466567;
                    }
                    356 => {
                        input_sample_l = 0.05987815008270516;
                    }
                    357 => {
                        input_sample_l = 0.014435374195379498;
                    }
                    358 => {
                        input_sample_l = -0.01416082682241288;
                    }
                    359 => {
                        input_sample_l = -0.02179057340433982;
                    }
                    360 => {
                        input_sample_l = -0.00991875400524927;
                    }
                    361 => {
                        input_sample_l = 0.0144048556859035;
                    }
                    362 => {
                        input_sample_l = 0.040742806215399635;
                    }
                    363 => {
                        input_sample_l = 0.059176224364757224;
                    }
                    364 => {
                        input_sample_l = 0.06378463850856043;
                    }
                    365 => {
                        input_sample_l = 0.05325551431348612;
                    }
                    366 => {
                        input_sample_l = 0.030244200529801323;
                    }
                    367 => {
                        input_sample_l = 0.000610370189825129;
                    }
                    368 => {
                        input_sample_l = -0.017395908039796223;
                    }
                    369 => {
                        input_sample_l = -0.03991892567186507;
                    }
                    370 => {
                        input_sample_l = -0.05279785588366353;
                    }
                    371 => {
                        input_sample_l = -0.055544640949430915;
                    }
                    372 => {
                        input_sample_l = -0.04315388767632077;
                    }
                    373 => {
                        input_sample_l = -0.02121072172429587;
                    }
                    374 => {
                        input_sample_l = 0.004119998779564807;
                    }
                    375 => {
                        input_sample_l = 0.029237089717093417;
                    }
                    376 => {
                        input_sample_l = 0.04898292298684652;
                    }
                    377 => {
                        input_sample_l = 0.061739779160740985;
                    }
                    378 => {
                        input_sample_l = 0.06714167455092013;
                    }
                    379 => {
                        input_sample_l = 0.06561574907712027;
                    }
                    380 => {
                        input_sample_l = 0.060305409215369116;
                    }
                    381 => {
                        input_sample_l = 0.052034773934446235;
                    }
                    382 => {
                        input_sample_l = 0.047731664098330635;
                    }
                    383 => {
                        input_sample_l = 0.042390805727103485;
                    }
                    384 => {
                        input_sample_l = 0.035096762749412515;
                    }
                    385 => {
                        input_sample_l = 0.02581901665578173;
                    }
                    386 => {
                        input_sample_l = 0.01278737468367565;
                    }
                    387 => {
                        input_sample_l = -0.004303229048738146;
                    }
                    388 => {
                        input_sample_l = -0.022461980612811756;
                    }
                    389 => {
                        input_sample_l = -0.04120070306985695;
                    }
                    390 => {
                        input_sample_l = -0.05813871425489068;
                    }
                    391 => {
                        input_sample_l = -0.07321509636188857;
                    }
                    392 => {
                        input_sample_l = -0.0772130211032442;
                    }
                    393 => {
                        input_sample_l = -0.0730014667955566;
                    }
                    394 => {
                        input_sample_l = -0.06393735026825778;
                    }
                    395 => {
                        input_sample_l = -0.054171188810083405;
                    }
                    396 => {
                        input_sample_l = -0.040773443937192996;
                    }
                    397 => {
                        input_sample_l = -0.03173984591937019;
                    }
                    398 => {
                        input_sample_l = -0.023682840204779284;
                    }
                    399 => {
                        input_sample_l = -0.020508796006347935;
                    }
                    400 => {
                        input_sample_l = -0.02591069139652708;
                    }
                    401 => {
                        input_sample_l = -0.04406944296060069;
                    }
                    402 => {
                        input_sample_l = -0.06564638679891363;
                    }
                    403 => {
                        input_sample_l = -0.0911602183596302;
                    }
                    404 => {
                        input_sample_l = -0.11710130905301074;
                    }
                    405 => {
                        input_sample_l = -0.14047884495040752;
                    }
                    406 => {
                        input_sample_l = -0.15277804269508966;
                    }
                    407 => {
                        input_sample_l = -0.149024266029542;
                    }
                    408 => {
                        input_sample_l = -0.12686747051118513;
                    }
                    409 => {
                        input_sample_l = -0.08493432321359913;
                    }
                    410 => {
                        input_sample_l = -0.027711283455610913;
                    }
                    411 => {
                        input_sample_l = 0.028779312074953458;
                    }
                    412 => {
                        input_sample_l = 0.08227909367687002;
                    }
                    413 => {
                        input_sample_l = 0.1205804191338847;
                    }
                    414 => {
                        input_sample_l = 0.1379456894515824;
                    }
                    415 => {
                        input_sample_l = 0.12833223975371563;
                    }
                    416 => {
                        input_sample_l = 0.09820999404919584;
                    }
                    417 => {
                        input_sample_l = 0.05734511379619739;
                    }
                    418 => {
                        input_sample_l = 0.014282781647999511;
                    }
                    419 => {
                        input_sample_l = -0.019440648174688036;
                    }
                    420 => {
                        input_sample_l = -0.040712406918241;
                    }
                    421 => {
                        input_sample_l = -0.05267578184575954;
                    }
                    422 => {
                        input_sample_l = -0.04916615325601986;
                    }
                    423 => {
                        input_sample_l = -0.03909492591601315;
                    }
                    424 => {
                        input_sample_l = -0.02404906231849125;
                    }
                    425 => {
                        input_sample_l = -0.010071346552629257;
                    }
                    426 => {
                        input_sample_l = -0.005920710050965997;
                    }
                    427 => {
                        input_sample_l = -0.004547377124546123;
                    }
                    428 => {
                        input_sample_l = -0.014008234275032894;
                    }
                    429 => {
                        input_sample_l = -0.021515906819055845;
                    }
                    430 => {
                        input_sample_l = -0.02700935773766298;
                    }
                    431 => {
                        input_sample_l = -0.03753836271980965;
                    }
                    432 => {
                        input_sample_l = -0.04352010979003274;
                    }
                    433 => {
                        input_sample_l = -0.04736556119693603;
                    }
                    434 => {
                        input_sample_l = -0.048159042443311956;
                    }
                    435 => {
                        input_sample_l = -0.045076553773308596;
                    }
                    436 => {
                        input_sample_l = -0.039216999953917135;
                    }
                    437 => {
                        input_sample_l = -0.030946245460066617;
                    }
                    438 => {
                        input_sample_l = -0.026490543076571026;
                    }
                    439 => {
                        input_sample_l = -0.02023412942106396;
                    }
                    440 => {
                        input_sample_l = -0.012085568178045071;
                    }
                    441 => {
                        input_sample_l = -0.007660265091097837;
                    }
                    442 => {
                        input_sample_l = -0.005615524956206025;
                    }
                    443 => {
                        input_sample_l = -0.005218784333018062;
                    }
                    444 => {
                        input_sample_l = -0.008698013626209382;
                    }
                    445 => {
                        input_sample_l = -0.015931019584948358;
                    }
                    446 => {
                        input_sample_l = -0.026521061586047025;
                    }
                    447 => {
                        input_sample_l = -0.03616502979338978;
                    }
                    448 => {
                        input_sample_l = -0.04373373935636472;
                    }
                    449 => {
                        input_sample_l = -0.04843370902859593;
                    }
                    450 => {
                        input_sample_l = -0.048616820085451914;
                    }
                    451 => {
                        input_sample_l = -0.04303181363841679;
                    }
                    452 => {
                        input_sample_l = -0.03216710505203414;
                    }
                    453 => {
                        input_sample_l = -0.019288055627308048;
                    }
                    454 => {
                        input_sample_l = -0.00415063650135816;
                    }
                    455 => {
                        input_sample_l = 0.010467967963499863;
                    }
                    456 => {
                        input_sample_l = 0.020539195303506577;
                    }
                    457 => {
                        input_sample_l = 0.025696942617877742;
                    }
                    458 => {
                        input_sample_l = 0.02737546063905759;
                    }
                    459 => {
                        input_sample_l = 0.023621683973509933;
                    }
                    460 => {
                        input_sample_l = 0.016358159505294963;
                    }
                    461 => {
                        input_sample_l = 0.008911523980224005;
                    }
                    462 => {
                        input_sample_l = 0.002319406720480971;
                    }
                    463 => {
                        input_sample_l = -0.002716266555986292;
                    }
                    464 => {
                        input_sample_l = -0.00589019154149;
                    }
                    465 => {
                        input_sample_l = -0.006683672787865927;
                    }
                    466 => {
                        input_sample_l = -0.005279821351970056;
                    }
                    467 => {
                        input_sample_l = -0.003387673764458231;
                    }
                    468 => {
                        input_sample_l = -0.001281896610614424;
                    }
                    _ => {}
                }
            }
            if self.framenumber_r > 0 && self.framenumber_r < 469 {
                match self.framenumber_r {
                    0 => {
                        input_sample_r = 0.0;
                    }
                    1 => {
                        input_sample_r = 0.04339791653981139;
                    }
                    2 => {
                        input_sample_r = 0.08301153790429396;
                    }
                    3 => {
                        input_sample_r = 0.11511748672475355;
                    }
                    4 => {
                        input_sample_r = 0.12927831354747155;
                    }
                    5 => {
                        input_sample_r = 0.12686735129886775;
                    }
                    6 => {
                        input_sample_r = 0.11594148648060548;
                    }
                    7 => {
                        input_sample_r = 0.11716222685964538;
                    }
                    8 => {
                        input_sample_r = 0.1524727383880123;
                    }
                    9 => {
                        input_sample_r = 0.2268170196008179;
                    }
                    10 => {
                        input_sample_r = 0.3626874504077273;
                    }
                    11 => {
                        input_sample_r = 0.5484259601889095;
                    }
                    12 => {
                        input_sample_r = 0.7619671897415082;
                    }
                    13 => {
                        input_sample_r = 0.9636671184044924;
                    }
                    14 => {
                        input_sample_r = 0.9707475318158514;
                    }
                    15 => {
                        input_sample_r = 0.9781331303219702;
                    }
                    16 => {
                        input_sample_r = 0.982344684629658;
                    }
                    17 => {
                        input_sample_r = 0.7796376451539659;
                    }
                    18 => {
                        input_sample_r = 0.4207650084310435;
                    }
                    19 => {
                        input_sample_r = -0.006744709806817921;
                    }
                    20 => {
                        input_sample_r = -0.42799813360209976;
                    }
                    21 => {
                        input_sample_r = -0.7766774689471115;
                    }
                    22 => {
                        input_sample_r = -0.9706560954997406;
                    }
                    23 => {
                        input_sample_r = -0.9767904351173438;
                    }
                    24 => {
                        input_sample_r = -0.9829246555220192;
                    }
                    25 => {
                        input_sample_r = -0.9132498254719689;
                    }
                    26 => {
                        input_sample_r = -0.7075214535581531;
                    }
                    27 => {
                        input_sample_r = -0.49825281533219407;
                    }
                    28 => {
                        input_sample_r = -0.31993042256660675;
                    }
                    29 => {
                        input_sample_r = -0.20496552838953835;
                    }
                    30 => {
                        input_sample_r = -0.15253389461928168;
                    }
                    31 => {
                        input_sample_r = -0.14597229586901464;
                    }
                    32 => {
                        input_sample_r = -0.16968553537064737;
                    }
                    33 => {
                        input_sample_r = -0.1984344481487473;
                    }
                    34 => {
                        input_sample_r = -0.21250371944303728;
                    }
                    35 => {
                        input_sample_r = -0.2006928178499711;
                    }
                    36 => {
                        input_sample_r = -0.16089608542863254;
                    }
                    37 => {
                        input_sample_r = -0.09897307599841312;
                    }
                    38 => {
                        input_sample_r = -0.028993060853602797;
                    }
                    39 => {
                        input_sample_r = 0.03183128223548082;
                    }
                    40 => {
                        input_sample_r = 0.08389657467909786;
                    }
                    41 => {
                        input_sample_r = 0.11502593119632556;
                    }
                    42 => {
                        input_sample_r = 0.11221822832453382;
                    }
                    43 => {
                        input_sample_r = 0.08218753814844203;
                    }
                    44 => {
                        input_sample_r = 0.023194305627918334;
                    }
                    45 => {
                        input_sample_r = -0.05743678853694274;
                    }
                    46 => {
                        input_sample_r = -0.14838325811761843;
                    }
                    47 => {
                        input_sample_r = -0.2307540265355389;
                    }
                    48 => {
                        input_sample_r = -0.29136474005829044;
                    }
                    49 => {
                        input_sample_r = -0.32316550378399006;
                    }
                    50 => {
                        input_sample_r = -0.31297220240607937;
                    }
                    51 => {
                        input_sample_r = -0.27021505535264145;
                    }
                    52 => {
                        input_sample_r = -0.1962676339759515;
                    }
                    53 => {
                        input_sample_r = -0.10916637737632383;
                    }
                    54 => {
                        input_sample_r = -0.026582098604999018;
                    }
                    55 => {
                        input_sample_r = 0.038179132206488234;
                    }
                    56 => {
                        input_sample_r = 0.07828116893551439;
                    }
                    57 => {
                        input_sample_r = 0.09006143280617694;
                    }
                    58 => {
                        input_sample_r = 0.082523241752678;
                    }
                    59 => {
                        input_sample_r = 0.0721773478273873;
                    }
                    60 => {
                        input_sample_r = 0.06042748325327311;
                    }
                    61 => {
                        input_sample_r = 0.06482226783074434;
                    }
                    62 => {
                        input_sample_r = 0.08108887180730613;
                    }
                    63 => {
                        input_sample_r = 0.10760981418073061;
                    }
                    64 => {
                        input_sample_r = 0.13632820844935453;
                    }
                    65 => {
                        input_sample_r = 0.15158770161320842;
                    }
                    66 => {
                        input_sample_r = 0.15112992397106845;
                    }
                    67 => {
                        input_sample_r = 0.12888157292428357;
                    }
                    68 => {
                        input_sample_r = 0.09479192098788415;
                    }
                    69 => {
                        input_sample_r = 0.05972555753532517;
                    }
                    70 => {
                        input_sample_r = 0.03405913342722861;
                    }
                    71 => {
                        input_sample_r = 0.030366274567705312;
                    }
                    72 => {
                        input_sample_r = 0.044954360523087246;
                    }
                    73 => {
                        input_sample_r = 0.07425260647175512;
                    }
                    74 => {
                        input_sample_r = 0.10373396347727896;
                    }
                    75 => {
                        input_sample_r = 0.11273704298562578;
                    }
                    76 => {
                        input_sample_r = 0.08649076719748527;
                    }
                    77 => {
                        input_sample_r = 0.019135343867610705;
                    }
                    78 => {
                        input_sample_r = -0.0831642496639913;
                    }
                    79 => {
                        input_sample_r = -0.19562674527695556;
                    }
                    80 => {
                        input_sample_r = -0.2837655119858395;
                    }
                    81 => {
                        input_sample_r = -0.3227992816702781;
                    }
                    82 => {
                        input_sample_r = -0.28831276989776305;
                    }
                    83 => {
                        input_sample_r = -0.1715166459392072;
                    }
                    84 => {
                        input_sample_r = 0.015076262894375438;
                    }
                    85 => {
                        input_sample_r = 0.24344984569109165;
                    }
                    86 => {
                        input_sample_r = 0.4695039025547045;
                    }
                    87 => {
                        input_sample_r = 0.6481313612021241;
                    }
                    88 => {
                        input_sample_r = 0.7445103638953826;
                    }
                    89 => {
                        input_sample_r = 0.7335539805676443;
                    }
                    90 => {
                        input_sample_r = 0.6180702717294839;
                    }
                    91 => {
                        input_sample_r = 0.4091373371077609;
                    }
                    92 => {
                        input_sample_r = 0.13504643105136266;
                    }
                    93 => {
                        input_sample_r = -0.16593175870509974;
                    }
                    94 => {
                        input_sample_r = -0.45113152142368856;
                    }
                    95 => {
                        input_sample_r = -0.6865548799093601;
                    }
                    96 => {
                        input_sample_r = -0.8422626995144507;
                    }
                    97 => {
                        input_sample_r = -0.9008897099212624;
                    }
                    98 => {
                        input_sample_r = -0.8564845633561206;
                    }
                    99 => {
                        input_sample_r = -0.7161583109527879;
                    }
                    100 => {
                        input_sample_r = -0.5008775263600574;
                    }
                    101 => {
                        input_sample_r = -0.2408252538755456;
                    }
                    102 => {
                        input_sample_r = 0.024720350314645832;
                    }
                    103 => {
                        input_sample_r = 0.264263707579577;
                    }
                    104 => {
                        input_sample_r = 0.44478343302743617;
                    }
                    105 => {
                        input_sample_r = 0.5408267321164587;
                    }
                    106 => {
                        input_sample_r = 0.5424442131186865;
                    }
                    107 => {
                        input_sample_r = 0.45149762432508317;
                    }
                    108 => {
                        input_sample_r = 0.27824142334543905;
                    }
                    109 => {
                        input_sample_r = 0.04892188596789453;
                    }
                    110 => {
                        input_sample_r = -0.2033480473873105;
                    }
                    111 => {
                        input_sample_r = -0.44563818971800906;
                    }
                    112 => {
                        input_sample_r = -0.642241408085574;
                    }
                    113 => {
                        input_sample_r = -0.7652022709582813;
                    }
                    114 => {
                        input_sample_r = -0.7915097029783015;
                    }
                    115 => {
                        input_sample_r = -0.7134726821189002;
                    }
                    116 => {
                        input_sample_r = -0.5370119184313487;
                    }
                    117 => {
                        input_sample_r = -0.28666477038605925;
                    }
                    118 => {
                        input_sample_r = 0.001312295907773064;
                    }
                    119 => {
                        input_sample_r = 0.27769209017487106;
                    }
                    120 => {
                        input_sample_r = 0.5004501480150761;
                    }
                    121 => {
                        input_sample_r = 0.6345199867629018;
                    }
                    122 => {
                        input_sample_r = 0.6662902319791254;
                    }
                    123 => {
                        input_sample_r = 0.6022919639045381;
                    }
                    124 => {
                        input_sample_r = 0.467062302583697;
                    }
                    125 => {
                        input_sample_r = 0.30106962607226784;
                    }
                    126 => {
                        input_sample_r = 0.14722343554521317;
                    }
                    127 => {
                        input_sample_r = 0.037049947355876335;
                    }
                    128 => {
                        input_sample_r = -0.013611493651844931;
                    }
                    129 => {
                        input_sample_r = -0.00317404419812625;
                    }
                    130 => {
                        input_sample_r = 0.051943218406018246;
                    }
                    131 => {
                        input_sample_r = 0.12366278859096042;
                    }
                    132 => {
                        input_sample_r = 0.190804582354503;
                    }
                    133 => {
                        input_sample_r = 0.2348740253154088;
                    }
                    134 => {
                        input_sample_r = 0.2438465863142796;
                    }
                    135 => {
                        input_sample_r = 0.2210183835874508;
                    }
                    136 => {
                        input_sample_r = 0.17716257019287698;
                    }
                    137 => {
                        input_sample_r = 0.1264706106756798;
                    }
                    138 => {
                        input_sample_r = 0.08041746459883418;
                    }
                    139 => {
                        input_sample_r = 0.04294013889767143;
                    }
                    140 => {
                        input_sample_r = 0.016022455901058993;
                    }
                    141 => {
                        input_sample_r = -0.009033717230445352;
                    }
                    142 => {
                        input_sample_r = -0.03940011101077312;
                    }
                    143 => {
                        input_sample_r = -0.0750767254399244;
                    }
                    144 => {
                        input_sample_r = -0.11740661336069835;
                    }
                    145 => {
                        input_sample_r = -0.16800701734946755;
                    }
                    146 => {
                        input_sample_r = -0.22016398453444022;
                    }
                    147 => {
                        input_sample_r = -0.26228012367595455;
                    }
                    148 => {
                        input_sample_r = -0.28758032567033914;
                    }
                    149 => {
                        input_sample_r = -0.2937146652879422;
                    }
                    150 => {
                        input_sample_r = -0.2823616605499436;
                    }
                    151 => {
                        input_sample_r = -0.25431467348979164;
                    }
                    152 => {
                        input_sample_r = -0.21976724391125227;
                    }
                    153 => {
                        input_sample_r = -0.18628784295144513;
                    }
                    154 => {
                        input_sample_r = -0.15747801236732087;
                    }
                    155 => {
                        input_sample_r = -0.1383120307776117;
                    }
                    156 => {
                        input_sample_r = -0.12991932145878485;
                    }
                    157 => {
                        input_sample_r = -0.13104850630939674;
                    }
                    158 => {
                        input_sample_r = -0.1360841795858639;
                    }
                    159 => {
                        input_sample_r = -0.142035408146611;
                    }
                    160 => {
                        input_sample_r = -0.14804755451338245;
                    }
                    161 => {
                        input_sample_r = -0.14771185090914649;
                    }
                    162 => {
                        input_sample_r = -0.1403872894219795;
                    }
                    163 => {
                        input_sample_r = -0.12677591498275712;
                    }
                    164 => {
                        input_sample_r = -0.10852548867732789;
                    }
                    165 => {
                        input_sample_r = -0.08743696020355854;
                    }
                    166 => {
                        input_sample_r = -0.06558534977996164;
                    }
                    167 => {
                        input_sample_r = -0.045076553773308596;
                    }
                    168 => {
                        input_sample_r = -0.026612617114475014;
                    }
                    169 => {
                        input_sample_r = -0.012787493895993006;
                    }
                    170 => {
                        input_sample_r = -0.005066191785638076;
                    }
                    171 => {
                        input_sample_r = -0.001739674252754382;
                    }
                    172 => {
                        input_sample_r = -0.001709155743278385;
                    }
                    173 => {
                        input_sample_r = -0.002258488913846334;
                    }
                    174 => {
                        input_sample_r = -0.001281896610614424;
                    }
                    175 => {
                        input_sample_r = 0.005188146611224708;
                    }
                    176 => {
                        input_sample_r = 0.018250307092806787;
                    }
                    177 => {
                        input_sample_r = 0.03814861369701224;
                    }
                    178 => {
                        input_sample_r = 0.06567678609607226;
                    }
                    179 => {
                        input_sample_r = 0.09769117938810389;
                    }
                    180 => {
                        input_sample_r = 0.12882053590533157;
                    }
                    181 => {
                        input_sample_r = 0.156012885487228;
                    }
                    182 => {
                        input_sample_r = 0.17749827379711294;
                    }
                    183 => {
                        input_sample_r = 0.18900399029541917;
                    }
                    184 => {
                        input_sample_r = 0.1888513977480392;
                    }
                    185 => {
                        input_sample_r = 0.1781696810055849;
                    }
                    186 => {
                        input_sample_r = 0.15680648594653157;
                    }
                    187 => {
                        input_sample_r = 0.12717253639362774;
                    }
                    188 => {
                        input_sample_r = 0.09524969863002411;
                    }
                    189 => {
                        input_sample_r = 0.0664702673424482;
                    }
                    190 => {
                        input_sample_r = 0.043977768219855336;
                    }
                    191 => {
                        input_sample_r = 0.032014393292336796;
                    }
                    192 => {
                        input_sample_r = 0.03357083727561266;
                    }
                    193 => {
                        input_sample_r = 0.04724336794671468;
                    }
                    194 => {
                        input_sample_r = 0.07016300698904385;
                    }
                    195 => {
                        input_sample_r = 0.09604317987640003;
                    }
                    196 => {
                        input_sample_r = 0.11765064222418897;
                    }
                    197 => {
                        input_sample_r = 0.12717253639362774;
                    }
                    198 => {
                        input_sample_r = 0.12042782658650471;
                    }
                    199 => {
                        input_sample_r = 0.09720288323648793;
                    }
                    200 => {
                        input_sample_r = 0.05963400200689718;
                    }
                    201 => {
                        input_sample_r = 0.0144048556859035;
                    }
                    202 => {
                        input_sample_r = -0.029817060609454722;
                    }
                    203 => {
                        input_sample_r = -0.06463927598620572;
                    }
                    204 => {
                        input_sample_r = -0.08386617538193923;
                    }
                    205 => {
                        input_sample_r = -0.08551417489364307;
                    }
                    206 => {
                        input_sample_r = -0.07184176343546869;
                    }
                    207 => {
                        input_sample_r = -0.0509362268056277;
                    }
                    208 => {
                        input_sample_r = -0.028443727683034846;
                    }
                    209 => {
                        input_sample_r = -0.01046808717581722;
                    }
                    210 => {
                        input_sample_r = -0.002105896366466348;
                    }
                    211 => {
                        input_sample_r = -0.003662340349742205;
                    }
                    212 => {
                        input_sample_r = -0.01220764221594906;
                    }
                    213 => {
                        input_sample_r = -0.022248351046479778;
                    }
                    214 => {
                        input_sample_r = -0.02984757911893072;
                    }
                    215 => {
                        input_sample_r = -0.03134310529618222;
                    }
                    216 => {
                        input_sample_r = -0.024750988036439187;
                    }
                    217 => {
                        input_sample_r = -0.013550456632892937;
                    }
                    218 => {
                        input_sample_r = -0.000854637477950463;
                    }
                    219 => {
                        input_sample_r = 0.010071227340311899;
                    }
                    220 => {
                        input_sample_r = 0.016663344600054933;
                    }
                    221 => {
                        input_sample_r = 0.016846455656910918;
                    }
                    222 => {
                        input_sample_r = 0.01190233790887173;
                    }
                    223 => {
                        input_sample_r = 0.006378368480788599;
                    }
                    224 => {
                        input_sample_r = 0.004242072817468795;
                    }
                    225 => {
                        input_sample_r = 0.007934931676992095;
                    }
                    226 => {
                        input_sample_r = 0.01995934362346263;
                    }
                    227 => {
                        input_sample_r = 0.04101747280068361;
                    }
                    228 => {
                        input_sample_r = 0.0675078966646321;
                    }
                    229 => {
                        input_sample_r = 0.0952802171395001;
                    }
                    230 => {
                        input_sample_r = 0.11923760471694082;
                    }
                    231 => {
                        input_sample_r = 0.13486331999450665;
                    }
                    232 => {
                        input_sample_r = 0.13907487430219428;
                    }
                    233 => {
                        input_sample_r = 0.13028542436017945;
                    }
                    234 => {
                        input_sample_r = 0.10922729518295846;
                    }
                    235 => {
                        input_sample_r = 0.0777317165520188;
                    }
                    236 => {
                        input_sample_r = 0.03866742835810419;
                    }
                    237 => {
                        input_sample_r = -0.002929896122318273;
                    }
                    238 => {
                        input_sample_r = -0.04236040642994485;
                    }
                    239 => {
                        input_sample_r = -0.07522931798730438;
                    }
                    240 => {
                        input_sample_r = -0.09738611350566127;
                    }
                    241 => {
                        input_sample_r = -0.10559571176763216;
                    }
                    242 => {
                        input_sample_r = -0.09860685388470115;
                    }
                    243 => {
                        input_sample_r = -0.07764028023590816;
                    }
                    244 => {
                        input_sample_r = -0.04663299775658446;
                    }
                    245 => {
                        input_sample_r = -0.011505716498001124;
                    }
                    246 => {
                        input_sample_r = 0.021668380154118472;
                    }
                    247 => {
                        input_sample_r = 0.04855566385418256;
                    }
                    248 => {
                        input_sample_r = 0.06180081617969298;
                    }
                    249 => {
                        input_sample_r = 0.06024437219641712;
                    }
                    250 => {
                        input_sample_r = 0.04666339705374309;
                    }
                    251 => {
                        input_sample_r = 0.024995016899929806;
                    }
                    252 => {
                        input_sample_r = 6.1037019257179e-05;
                    }
                    253 => {
                        input_sample_r = -0.022461980612811756;
                    }
                    254 => {
                        input_sample_r = -0.03692799253028971;
                    }
                    255 => {
                        input_sample_r = -0.03894221415570552;
                    }
                    256 => {
                        input_sample_r = -0.026917802209234988;
                    }
                    257 => {
                        input_sample_r = -0.002624711027558301;
                    }
                    258 => {
                        input_sample_r = 0.029603311830805383;
                    }
                    259 => {
                        input_sample_r = 0.06445604571703238;
                    }
                    260 => {
                        input_sample_r = 0.09653147602801598;
                    }
                    261 => {
                        input_sample_r = 0.12082456720969267;
                    }
                    262 => {
                        input_sample_r = 0.13291013538804283;
                    }
                    263 => {
                        input_sample_r = 0.12985816522751548;
                    }
                    264 => {
                        input_sample_r = 0.11130267304025392;
                    }
                    265 => {
                        input_sample_r = 0.08017331652302621;
                    }
                    266 => {
                        input_sample_r = 0.042482361255531474;
                    }
                    267 => {
                        input_sample_r = 0.006225775933408613;
                    }
                    268 => {
                        input_sample_r = -0.020295166440015958;
                    }
                    269 => {
                        input_sample_r = -0.030457949308450662;
                    }
                    270 => {
                        input_sample_r = -0.020844499610583905;
                    }
                    271 => {
                        input_sample_r = 0.007202368236640523;
                    }
                    272 => {
                        input_sample_r = 0.04800633068361461;
                    }
                    273 => {
                        input_sample_r = 0.0926555061116367;
                    }
                    274 => {
                        input_sample_r = 0.13120097964445937;
                    }
                    275 => {
                        input_sample_r = 0.1549752561650441;
                    }
                    276 => {
                        input_sample_r = 0.15885122608142338;
                    }
                    277 => {
                        input_sample_r = 0.1427982516711936;
                    }
                    278 => {
                        input_sample_r = 0.11133319154972991;
                    }
                    279 => {
                        input_sample_r = 0.07181112571367534;
                    }
                    280 => {
                        input_sample_r = 0.032472170934476755;
                    }
                    281 => {
                        input_sample_r = 0.000732444227729118;
                    }
                    282 => {
                        input_sample_r = -0.01861664841883611;
                    }
                    283 => {
                        input_sample_r = -0.02490358058381917;
                    }
                    284 => {
                        input_sample_r = -0.020722425572679917;
                    }
                    285 => {
                        input_sample_r = -0.0106817167421492;
                    }
                    286 => {
                        input_sample_r = 3.0518509781182e-05;
                    }
                    287 => {
                        input_sample_r = 0.006958220160832545;
                    }
                    288 => {
                        input_sample_r = 0.007538071840876492;
                    }
                    289 => {
                        input_sample_r = 0.001831110568865017;
                    }
                    290 => {
                        input_sample_r = -0.00817919896511743;
                    }
                    291 => {
                        input_sample_r = -0.01950168519364003;
                    }
                    292 => {
                        input_sample_r = -0.028443727683034846;
                    }
                    293 => {
                        input_sample_r = -0.03167880890041819;
                    }
                    294 => {
                        input_sample_r = -0.027467135379802936;
                    }
                    295 => {
                        input_sample_r = -0.016083612132328343;
                    }
                    296 => {
                        input_sample_r = 0.000518814661397137;
                    }
                    297 => {
                        input_sample_r = 0.019593121509750663;
                    }
                    298 => {
                        input_sample_r = 0.03778239158330027;
                    }
                    299 => {
                        input_sample_r = 0.05212632946287423;
                    }
                    300 => {
                        input_sample_r = 0.06094629791436506;
                    }
                    301 => {
                        input_sample_r = 0.06360152745170446;
                    }
                    302 => {
                        input_sample_r = 0.05993918710165715;
                    }
                    303 => {
                        input_sample_r = 0.05038677442274239;
                    }
                    304 => {
                        input_sample_r = 0.03671424375164037;
                    }
                    305 => {
                        input_sample_r = 0.02172941717307047;
                    }
                    306 => {
                        input_sample_r = 0.008453746338084048;
                    }
                    307 => {
                        input_sample_r = -0.000579970892666489;
                    }
                    308 => {
                        input_sample_r = -0.003814932897122191;
                    }
                    309 => {
                        input_sample_r = -0.000793600458998469;
                    }
                    310 => {
                        input_sample_r = 0.007507553331400495;
                    }
                    311 => {
                        input_sample_r = 0.01965415852870266;
                    }
                    312 => {
                        input_sample_r = 0.03369291131351664;
                    }
                    313 => {
                        input_sample_r = 0.04757907155095065;
                    }
                    314 => {
                        input_sample_r = 0.05954244647846919;
                    }
                    315 => {
                        input_sample_r = 0.06888122959105197;
                    }
                    316 => {
                        input_sample_r = 0.07596164300241096;
                    }
                    317 => {
                        input_sample_r = 0.08182131603473006;
                    }
                    318 => {
                        input_sample_r = 0.08786410012390515;
                    }
                    319 => {
                        input_sample_r = 0.09494451353526413;
                    }
                    320 => {
                        input_sample_r = 0.10254374160771508;
                    }
                    321 => {
                        input_sample_r = 0.10834225840815455;
                    }
                    322 => {
                        input_sample_r = 0.10925781369243445;
                    }
                    323 => {
                        input_sample_r = 0.10257426011719108;
                    }
                    324 => {
                        input_sample_r = 0.08603298955534532;
                    }
                    325 => {
                        input_sample_r = 0.05874896523209326;
                    }
                    326 => {
                        input_sample_r = 0.02255341692892239;
                    }
                    327 => {
                        input_sample_r = -0.017701093134556194;
                    }
                    328 => {
                        input_sample_r = -0.0557277520062869;
                    }
                    329 => {
                        input_sample_r = -0.08502587874202712;
                    }
                    330 => {
                        input_sample_r = -0.10007174233954902;
                    }
                    331 => {
                        input_sample_r = -0.09766078009094524;
                    }
                    332 => {
                        input_sample_r = -0.07873906578997171;
                    }
                    333 => {
                        input_sample_r = -0.04822007946226395;
                    }
                    334 => {
                        input_sample_r = -0.013458901104464944;
                    }
                    335 => {
                        input_sample_r = 0.017304233299050873;
                    }
                    336 => {
                        input_sample_r = 0.036439577166356395;
                    }
                    337 => {
                        input_sample_r = 0.03903365047181615;
                    }
                    338 => {
                        input_sample_r = 0.024567757767265847;
                    }
                    339 => {
                        input_sample_r = -0.003753895878170197;
                    }
                    340 => {
                        input_sample_r = -0.04062085138981301;
                    }
                    341 => {
                        input_sample_r = -0.07855595473311572;
                    }
                    342 => {
                        input_sample_r = -0.10913585886684783;
                    }
                    343 => {
                        input_sample_r = -0.12497520371074565;
                    }
                    344 => {
                        input_sample_r = -0.12161816766838596;
                    }
                    345 => {
                        input_sample_r = -0.09759974307199325;
                    }
                    346 => {
                        input_sample_r = -0.0541406703006074;
                    }
                    347 => {
                        input_sample_r = 0.004272591326944792;
                    }
                    348 => {
                        input_sample_r = 0.06985782189428388;
                    }
                    349 => {
                        input_sample_r = 0.1333068760112308;
                    }
                    350 => {
                        input_sample_r = 0.18546372398327585;
                    }
                    351 => {
                        input_sample_r = 0.21808848746482742;
                    }
                    352 => {
                        input_sample_r = 0.22541304895199438;
                    }
                    353 => {
                        input_sample_r = 0.20658289017944884;
                    }
                    354 => {
                        input_sample_r = 0.16638941713492233;
                    }
                    355 => {
                        input_sample_r = 0.11395778336466567;
                    }
                    356 => {
                        input_sample_r = 0.05987815008270516;
                    }
                    357 => {
                        input_sample_r = 0.014435374195379498;
                    }
                    358 => {
                        input_sample_r = -0.01416082682241288;
                    }
                    359 => {
                        input_sample_r = -0.02179057340433982;
                    }
                    360 => {
                        input_sample_r = -0.00991875400524927;
                    }
                    361 => {
                        input_sample_r = 0.0144048556859035;
                    }
                    362 => {
                        input_sample_r = 0.040742806215399635;
                    }
                    363 => {
                        input_sample_r = 0.059176224364757224;
                    }
                    364 => {
                        input_sample_r = 0.06378463850856043;
                    }
                    365 => {
                        input_sample_r = 0.05325551431348612;
                    }
                    366 => {
                        input_sample_r = 0.030244200529801323;
                    }
                    367 => {
                        input_sample_r = 0.000610370189825129;
                    }
                    368 => {
                        input_sample_r = -0.017395908039796223;
                    }
                    369 => {
                        input_sample_r = -0.03991892567186507;
                    }
                    370 => {
                        input_sample_r = -0.05279785588366353;
                    }
                    371 => {
                        input_sample_r = -0.055544640949430915;
                    }
                    372 => {
                        input_sample_r = -0.04315388767632077;
                    }
                    373 => {
                        input_sample_r = -0.02121072172429587;
                    }
                    374 => {
                        input_sample_r = 0.004119998779564807;
                    }
                    375 => {
                        input_sample_r = 0.029237089717093417;
                    }
                    376 => {
                        input_sample_r = 0.04898292298684652;
                    }
                    377 => {
                        input_sample_r = 0.061739779160740985;
                    }
                    378 => {
                        input_sample_r = 0.06714167455092013;
                    }
                    379 => {
                        input_sample_r = 0.06561574907712027;
                    }
                    380 => {
                        input_sample_r = 0.060305409215369116;
                    }
                    381 => {
                        input_sample_r = 0.052034773934446235;
                    }
                    382 => {
                        input_sample_r = 0.047731664098330635;
                    }
                    383 => {
                        input_sample_r = 0.042390805727103485;
                    }
                    384 => {
                        input_sample_r = 0.035096762749412515;
                    }
                    385 => {
                        input_sample_r = 0.02581901665578173;
                    }
                    386 => {
                        input_sample_r = 0.01278737468367565;
                    }
                    387 => {
                        input_sample_r = -0.004303229048738146;
                    }
                    388 => {
                        input_sample_r = -0.022461980612811756;
                    }
                    389 => {
                        input_sample_r = -0.04120070306985695;
                    }
                    390 => {
                        input_sample_r = -0.05813871425489068;
                    }
                    391 => {
                        input_sample_r = -0.07321509636188857;
                    }
                    392 => {
                        input_sample_r = -0.0772130211032442;
                    }
                    393 => {
                        input_sample_r = -0.0730014667955566;
                    }
                    394 => {
                        input_sample_r = -0.06393735026825778;
                    }
                    395 => {
                        input_sample_r = -0.054171188810083405;
                    }
                    396 => {
                        input_sample_r = -0.040773443937192996;
                    }
                    397 => {
                        input_sample_r = -0.03173984591937019;
                    }
                    398 => {
                        input_sample_r = -0.023682840204779284;
                    }
                    399 => {
                        input_sample_r = -0.020508796006347935;
                    }
                    400 => {
                        input_sample_r = -0.02591069139652708;
                    }
                    401 => {
                        input_sample_r = -0.04406944296060069;
                    }
                    402 => {
                        input_sample_r = -0.06564638679891363;
                    }
                    403 => {
                        input_sample_r = -0.0911602183596302;
                    }
                    404 => {
                        input_sample_r = -0.11710130905301074;
                    }
                    405 => {
                        input_sample_r = -0.14047884495040752;
                    }
                    406 => {
                        input_sample_r = -0.15277804269508966;
                    }
                    407 => {
                        input_sample_r = -0.149024266029542;
                    }
                    408 => {
                        input_sample_r = -0.12686747051118513;
                    }
                    409 => {
                        input_sample_r = -0.08493432321359913;
                    }
                    410 => {
                        input_sample_r = -0.027711283455610913;
                    }
                    411 => {
                        input_sample_r = 0.028779312074953458;
                    }
                    412 => {
                        input_sample_r = 0.08227909367687002;
                    }
                    413 => {
                        input_sample_r = 0.1205804191338847;
                    }
                    414 => {
                        input_sample_r = 0.1379456894515824;
                    }
                    415 => {
                        input_sample_r = 0.12833223975371563;
                    }
                    416 => {
                        input_sample_r = 0.09820999404919584;
                    }
                    417 => {
                        input_sample_r = 0.05734511379619739;
                    }
                    418 => {
                        input_sample_r = 0.014282781647999511;
                    }
                    419 => {
                        input_sample_r = -0.019440648174688036;
                    }
                    420 => {
                        input_sample_r = -0.040712406918241;
                    }
                    421 => {
                        input_sample_r = -0.05267578184575954;
                    }
                    422 => {
                        input_sample_r = -0.04916615325601986;
                    }
                    423 => {
                        input_sample_r = -0.03909492591601315;
                    }
                    424 => {
                        input_sample_r = -0.02404906231849125;
                    }
                    425 => {
                        input_sample_r = -0.010071346552629257;
                    }
                    426 => {
                        input_sample_r = -0.005920710050965997;
                    }
                    427 => {
                        input_sample_r = -0.004547377124546123;
                    }
                    428 => {
                        input_sample_r = -0.014008234275032894;
                    }
                    429 => {
                        input_sample_r = -0.021515906819055845;
                    }
                    430 => {
                        input_sample_r = -0.02700935773766298;
                    }
                    431 => {
                        input_sample_r = -0.03753836271980965;
                    }
                    432 => {
                        input_sample_r = -0.04352010979003274;
                    }
                    433 => {
                        input_sample_r = -0.04736556119693603;
                    }
                    434 => {
                        input_sample_r = -0.048159042443311956;
                    }
                    435 => {
                        input_sample_r = -0.045076553773308596;
                    }
                    436 => {
                        input_sample_r = -0.039216999953917135;
                    }
                    437 => {
                        input_sample_r = -0.030946245460066617;
                    }
                    438 => {
                        input_sample_r = -0.026490543076571026;
                    }
                    439 => {
                        input_sample_r = -0.02023412942106396;
                    }
                    440 => {
                        input_sample_r = -0.012085568178045071;
                    }
                    441 => {
                        input_sample_r = -0.007660265091097837;
                    }
                    442 => {
                        input_sample_r = -0.005615524956206025;
                    }
                    443 => {
                        input_sample_r = -0.005218784333018062;
                    }
                    444 => {
                        input_sample_r = -0.008698013626209382;
                    }
                    445 => {
                        input_sample_r = -0.015931019584948358;
                    }
                    446 => {
                        input_sample_r = -0.026521061586047025;
                    }
                    447 => {
                        input_sample_r = -0.03616502979338978;
                    }
                    448 => {
                        input_sample_r = -0.04373373935636472;
                    }
                    449 => {
                        input_sample_r = -0.04843370902859593;
                    }
                    450 => {
                        input_sample_r = -0.048616820085451914;
                    }
                    451 => {
                        input_sample_r = -0.04303181363841679;
                    }
                    452 => {
                        input_sample_r = -0.03216710505203414;
                    }
                    453 => {
                        input_sample_r = -0.019288055627308048;
                    }
                    454 => {
                        input_sample_r = -0.00415063650135816;
                    }
                    455 => {
                        input_sample_r = 0.010467967963499863;
                    }
                    456 => {
                        input_sample_r = 0.020539195303506577;
                    }
                    457 => {
                        input_sample_r = 0.025696942617877742;
                    }
                    458 => {
                        input_sample_r = 0.02737546063905759;
                    }
                    459 => {
                        input_sample_r = 0.023621683973509933;
                    }
                    460 => {
                        input_sample_r = 0.016358159505294963;
                    }
                    461 => {
                        input_sample_r = 0.008911523980224005;
                    }
                    462 => {
                        input_sample_r = 0.002319406720480971;
                    }
                    463 => {
                        input_sample_r = -0.002716266555986292;
                    }
                    464 => {
                        input_sample_r = -0.00589019154149;
                    }
                    465 => {
                        input_sample_r = -0.006683672787865927;
                    }
                    466 => {
                        input_sample_r = -0.005279821351970056;
                    }
                    467 => {
                        input_sample_r = -0.003387673764458231;
                    }
                    468 => {
                        input_sample_r = -0.001281896610614424;
                    }
                    _ => {}
                }
            }
            input_sample_l *= self.outlevel_l;
            input_sample_r *= self.outlevel_r;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
