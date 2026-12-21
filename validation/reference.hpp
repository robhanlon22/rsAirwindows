// Test host only. Built separately against the original Airwindows checkout.
// Avoid an SDK dependency by supplying only the names the sources use.
#include <algorithm>
#include <array>
#include <cstdint>
#include <type_traits>
#include <tuple>
#include <iterator>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <climits>
#include <deque>
#include <limits>
#include <initializer_list>
#include <math.h>
#include <memory>
#include <set>
#include <string>
#include <string_view>
#include <vector>

// The Mac reference uses Park-Miller. MatrixVerb and Reverb draw their
// initial phases in the constructor. TapeDust draws while processing.
// Each generated batch runs one render at a time in a separate process.
namespace reference_random {
    static_assert(RAND_MAX == 2147483647);
    static unsigned long long state = 1;
    void reset() { state = 1; }
    int rand() {
        state = state * 16807 % 2147483647;
        return static_cast<int>(state);
    }
}

// Reversible 2 ms transitions. Render the initially loaded setting
// immediately, even for the first sample of a non-default preset.
// Solve for the inputs to the two original C++ delay elements after
// substituting a first-order all-pass for each one. The original statements
// still compute the two outputs. Convert them back to delay memory on exit.
struct AngleDelays {
    double &slope, &position;
    const double previousSlope, previousPosition, q;
    AngleDelays(double& a, double& p, double x, double f, double resonance, double rate)
        : slope(a), position(p), previousSlope(a), previousPosition(p),
          q((44100.-rate)/(44100.+rate)) {
        if (q == 0.) return;
        double k = (1.-f*f)*f*resonance;
        double aa = 1.-q*(1.-f), ab = q*f, ba = -k, bb = 1.-q*(1.-f*f);
        double u = f*(x-p-a), v = f*f*(x-p)+k*a;
        double det = aa*bb - ab*ba;
        slope += q*(bb*u-ab*v)/det;
        position += q*(aa*v-ba*u)/det;
    }
    ~AngleDelays() {
        if (q == 0.) return;
        slope += q*(slope-previousSlope);
        position += q*(position-previousPosition);
    }
};

// Feed an all-pass delay into the original single-pole assignments.
// The next statement consumes the output before we update the delay.
struct PoleDelay {
    double& state;
    double saved, q;
    PoleDelay(double& state, double input, double amount, double rate, bool audio=true)
        : state(state), q((44100.-rate)/(44100.+rate)) {
        if (audio && amount < 0.00002) {
            double d=1.-amount/0.00002;
            double retain=1.-d*d*(3.-2.*d)/128.;
            double b=retain*(1.-amount);
            saved=fabs(state)<1.e-30 ? 0. : state;
            state=retain*((1.-q)*saved+q*amount*input)/(1.-q*b);
            return;
        }
        saved=state;
        state += q*amount*(input-state)/(1.-q*(1.-amount));
    }
    ~PoleDelay() { state += q*(state-saved); }
};

struct StripIdle {
    int silence=0, missed=0, idle=0;
    void advance(bool active, double input, std::initializer_list<double*> poles) {
        if (fabs(input) >= 1.18e-23) silence = 0;
        else if (silence<=2048) ++silence;
        if (!active) {
            if (idle < 2048) ++idle;
            if (silence > 2048 && missed < 2048) ++missed;
        } else if (idle) {
            double gain = idle>=2048 ? 0. : pow(127./128.,missed);
            for (auto p : poles) *p *= gain;
            missed = idle = 0;
        }
    }
};

inline double consoleEngagement(double distance) {
    const double x=fmin(distance*127.,1.);
    return x*x*(3.-2.*x);
}
struct BypassFade {
    double value = -1.;
    double follow(double target, double rate) {
        if (value < 0.) value = target;
        if (value < target) value=fmin(target,value+500./rate);
        else if (value > target) value=fmax(target,value-500./rate);
        return value;
    }
};
template<typename T> struct SettingBlend {
    T a = -1, b = -1;
    double mix = 0.;
    bool start, promote;
    void follow(T request, double rate) {
        start = promote = false;
        if (a == -1) a = b = request;
        if (a == b) {
            if (request == a) return;
            b = request;
            start = true;
        }
        mix += (request == a ? -500. : 500.) / rate;
        if (mix >= 1. || mix <= 0.) {
            if (mix >= 1.) {
                promote = true;
                a = b;
            }
            b = a;
            mix = 0.;
        }
    }
};

using SettingFade = SettingBlend<int>;

// The two copies share their source sample. A third setting waits
// until one voice is free, and a reversal preserves the original clock.
template<class Key,class State,bool Ease=false> struct CapturePair {
    SettingFade choice;
    Key keys[2]{};
    State voices[2]{};
    template<class Run>
    std::array<double,2> render(const Key& key,double rate,Run run) {
        if(choice.a<0) keys[0]=key;
        int current=choice.a<0 ? 0 : choice.a;
        choice.follow(keys[current]==key ? current : 1-current,rate);
        if(choice.start) {
            keys[choice.b]=key;
            voices[choice.b]=voices[choice.a];
        }
        auto result=run(keys[choice.a],voices[choice.a]);
        if(choice.a!=choice.b) {
            auto next=run(keys[choice.b],voices[choice.b]);
            const double x=choice.mix;
            const double weight=Ease ? x*x*(3.-2.*x) : x;
            for(int i=0;i<2;++i)
                result[i]=result[i]*(1.-weight)+next[i]*weight;
        }
        return result;
    }
};

// Select one of two complete sets of delay heads. Advance a pitch
// oscillator once for a shared sweep or once per independent voice.
struct TapFade : SettingFade {
    double x[2]={},y[2]={};
    void select(double u,double v,double rate) {
        if (a<0) { x[0]=u; y[0]=v; }
        int slot=a<0?0:a;
        follow(x[slot]==u && y[slot]==v ? slot:1-slot,rate);
        if (start) { x[b]=u; y[b]=v; }
    }
    void chase(double target, double rate) {
        if (a >= 0 && a == b && fabs(x[a]-target) <= 1000.) {
            double step = 1.-pow(0.999, 1./((1./44100.)*rate));
            double next = x[a]+(target-x[a])*step;
            if (next == x[a]) next = target;
            x[a] = next < 2*std::numeric_limits<double>::min()/1.18e-23 ? 0. : next;
        } else select(target, 0., rate);
    }
    template<class Read>
    double blend(Read read) const {
        double first = read(x[a]);
        return a == b ? first : first*(1.-mix)+read(x[b])*mix;
    }
};

// A moving target starts its next ramp at the last rendered value.
inline double detectorStep(double old,double next,double scale) {
    return scale==1. ? next : old+(next-old)/scale;
}
inline double detectorDuration(double frames,double scale) {
    return (frames-0.5)*scale+0.5;
}



inline double crushExcitation(double x) {
    double u=std::clamp(2.*fabs(x)/std::numeric_limits<double>::epsilon()-1.,0.,1.);
    return u*u*(3.-2.*u);
}

struct ControlRamp {
    double current = 0., target = 0., increment = 0.;
    int left = 0;
    bool loaded = false;
    double follow(double x, int length) {
        if (!loaded || !length) {
            loaded = true;
            current = target = x;
            left = 0;
        }
        if (target != x) {
            target = x;
            left = length;
            increment = (target-current)/length;
        }
        if (left > 0) current = --left ? current+increment : target;
        return current;
    }
};

struct GainRamp {
    ControlRamp first, second;
    bool armed=false;
    void retrace(double target) {
        if (!first.loaded || first.target==target) return;
        if (!first.left && !second.left) { armed=true; return; }
        if (!armed) return;
        armed=false;
        if (!first.left || !second.left || (first.current-target)*first.increment<=0. ||
            (second.current-target)*second.increment<=0.) return;
        const double a=(first.current-target)/first.increment;
        const double b=(second.current-target)/second.increment;
        const double frames=ceil(fmax(a,b))+1.;
        if (frames>=second.left) return;
        first.follow(target,0);
        second.target=target;
        second.left=int(frames);
        second.increment=(target-second.current)/frames;
    }
    double level(double x,int duration) {
        retrace(x);
        return follow(x,duration);
    }
    double follow(double x,int duration) {
        return second.follow(first.follow(x,duration/2),duration/2);
    }
};

inline double stageFraction(double distance) {
    const double x=fmin(1.,distance*32.);
    return x*x*(3.-2.*x);
}

inline double ceilingDepth(double depth) {
    return floor(depth)+stageFraction(depth-floor(depth));
}

inline double floorDepth(double depth) {
    return ceil(depth)-stageFraction(ceil(depth)-depth);
}

// Weights of the original cascade outputs. A pole can fade in while
// other poles are still fading out from an earlier depth change.
template<int N> struct StageFade {
    bool loaded = false;
    double through[N] = {};
    int end = 0;
    ControlRamp cutoff, normalization;
    void select(double count, double rate) {
        end = 0;
        for (int i = 0; i < N; ++i) {
            const double target = std::clamp(count-i,0.,1.);
            through[i]=loaded ? std::clamp(target,through[i]-500./rate,through[i]+500./rate) : target;
            if (through[i]) end = i+1;
        }
        loaded = true;
    }
    double tap(int n) const {
        return (n ? through[n-1] : 1.) - (n < N ? through[n] : 0.);
    }
    double residual(double depth, int length) {
        const double count = ceilingDepth(depth);
        const double target = count * (1./depth);
        const double gain = normalization.follow(target,length);
        if (gain == target && end == count && through[end-1] == 1.) return 1./depth;
        double total = 0.;
        for (double x: through) total += x;
        return gain / fmax(1.,total);
    }
};

// The two complementary bands in BezEQ2 read different positions in
// their own histories. Share the read position between stereo channels.
struct AlignedBand {
    int a = -1, b = -1;
    double mix = 0.;
    void advance(int age, double rate) {
        if (a == -1) a = b = age;
        if (a == b) b = age;
        if (a == b) return;
        mix += (age == a ? -500. : 500.) / rate;
        if (mix <= 0. || mix >= 1.) {
            if (mix >= 1.) a = b;
            b = a;
            mix = 0.;
        }
    }
    double read(double* ring, int write) const {
        double x = ring[(write-a+4096)%4096];
        double y = ring[(write-b+4096)%4096];
        return x+(y-x)*mix;
    }
};

// Reuse the upstream sinc table, sample buffer and read direction.
// Interpolate complete impulse responses at their actual sample offsets.
struct FirFade {
    std::array<double,8192> current = {}, target = {};
    int last = 0, remaining = 0;
    static void add(std::array<double,8192>& next,int& upper,double *taps,
                    const int *offsets,int n,int center,double gain,double rate,int aligned=0) {
        for (int i = 1; i < n; ++i) {
            // Scatter each coefficient onto its four host samples. The
            // processor uses the dual operation on the audio history.
            const double scale=rate/44100.;
            double age=scale*(offsets ? offsets[i] : i);
            if (aligned) age=aligned+(offsets[i]-center+1)*scale-1.;
            const int delay=int(age);
            const double f=age-delay, tap=taps[i]*gain;
            for(int j=-1; j<=2; ++j) {
                double w=tap;
                for(int k=-1; k<=2; ++k) if(k!=j) w*=(f-k)/(j-k);
                next[delay+j]+=w;
            }
            upper=std::max(upper,delay+2);
        }
    }
    void tune(const std::array<double,8192>& next,int upper,double rate) {
        if (last == 0) current = next;
        else if (next != target) remaining = int(0.002*rate);
        last = std::max(last,upper);
        target = next;
    }
    void convolve(double *l, double *r, int pos, double &left, double &right) {
        left = right = 0.;
        for (int i = 0; i <= last; ++i) {
            double &v = current[i];
            if (remaining == 1) v = target[i];
            if (remaining > 1) {
                v += (target[i]-v)/remaining;
                if (fabs(v) < 1e-30) v = 0.;
            }
            if (!v) continue;
            left += l[(pos+i)%32768]*v;
            right += r[(pos+i)%32768]*v;
        }
        if (remaining > 0) --remaining;
    }
};

// Prefix outputs of the same cascade meet at integer distances. The
// fractional pole is a real stage with a history, including its idle time.
struct DistancePoles {
    double memory[53] = {};
    unsigned age[53] = {};
    bool active[53] = {};
    ControlRamp ramp;
    double previous{};
    double filter(double x, int steps, double fraction, double reference, double rate) {
        const double ratio=rate/reference, slope=2.*ratio*ratio;
        const double anchor=sin((M_PI*0.25)/ratio);
        const double q=rate==reference ? 0. : 0.25*(slope-1./(anchor*anchor));
        const double amount=2./(1.+sqrt(1.+4.*(q+slope)));
        const double lead=0.5*(sqrt(1.+4.*q)-1.);
        double last=previous;
        previous=x;
        const double pos = ramp.follow(steps+fraction, int(0.002*rate));
        steps = int(pos);
        fraction = float(pos-steps);
        double selected = x;
        for (int i = 0; i < 53; ++i) {
            if (i > steps || (i == steps && fraction == 0.)) {
                if (!active[i] || ++age[i] >= 2048) {
                    active[i] = false;
                    continue;
                }
            } else age[i] = 0;
            const double prior = x;
            if (active[i]) x = amount*(x+lead*(x-last)) + (1.-amount)*memory[i];
            last=memory[i];
            memory[i] = lead==0. ? float(x) : x;
            active[i] = true;
            if (i < steps) selected = x;
            if (i == steps) selected = prior+(x-prior)*fraction;
        }
        return selected;
    }
};

// Integrate a fractional number of design samples. The old stepped
// sampler collected n+1 samples of weight 1/n before restarting.
struct CaptureInterval {
    bool ready;
    double current, next;
    CaptureInterval(double& phase, double speed, double rate) {
        double gain = 1.+speed, tick = speed/gain;
        if (phase==1.) phase=1.-tick;
        double step=tick*(44100./rate);
        phase+=step;
        ready=phase>=1.;
        if (ready) phase-=1.;
        double spill=ready ? phase : 0.;
        current=(step-spill)*gain;
        next=spill*gain;
    }
};

struct TapeBand {
    double last=0.,older=0.,out1=0.,out2=0.;
    double apply(double x,double scale) {
        if(scale<=1.) return x;
        return lowpass(x,fmin(0.499,0.5/scale));
    }
    double lowpass(double x,double cutoff) {
        double g=tan(M_PI*cutoff);
        double denom=1.+sqrt(2.)*g+g*g;
        double y=(g*g*(x+2.*last+older)-2.*(g*g-1.)*out1-(1.-sqrt(2.)*g+g*g)*out2)/denom;
        older=last; last=x; out2=out1; out1=y;
        return y;
    }
};

// Keep complete histories in the reference. The processor uses fixed
// rings and precomputed taps. Evaluate the cubic directly here.
// Use absolute sample numbers for reference dither draws.
struct Draws {
    std::vector<double> values;
    double previous(double hz) const {
        const double phase=fmod(double(values.size())*hz,44100.);
        const size_t age=size_t((hz+phase)/44100.);
        return age<=values.size() ? values[values.size()-age] : 0.;
    }
    double at(int lag,double hz) const {
        double phase=fmod(double(values.size())*hz,44100.);
        int age=int((lag*hz+phase)/44100.);
        return age<int(values.size()) ? values[values.size()-1-age] : 0.;
    }
    double push(double x,int lag,double hz) {
        values.push_back(x);
        return at(lag,hz);
    }
};

// Independent reference for discrete mode changes. Only two endpoints
// can be audible. Reverse immediately or finish the current transition
// before accepting a third choice.
struct MenuFade {
    int from=-1, to=-1;
    double mix=0.;

    void advance(int request,double rate) {
        if(from<0) from=to=request;
        if(from==to) to=request;
        if(from==to) return;
        mix+=(request==from ? -500. : 500.)/rate;
        if(mix>=1. || mix<=0.) {
            if(mix>=1.) from=to;
            to=from;
            mix=0.;
        }
    }

    template<class T> void prepare(int request,double rate,T &states) {
        const int a=from, b=to;
        advance(request,rate);
        if(a<0) return;
        if(a!=b && a!=from) std::swap(states[0],states[1]);
        else if(from!=to && b!=to) states[1]=states[0];
    }

    using Frame=std::array<double,2>;
    Frame blend(Frame x,Frame y) const {
        return {x[0]*(1.-mix)+y[0]*mix, x[1]*(1.-mix)+y[1]*mix};
    }
    template<bool soften=false,class F> Frame render(int request,double rate,F run) {
        advance(request,rate);
        auto a=run(from);
        if(from==to) return a;
        if constexpr(soften) {
            auto ease=[](double x){ return x*x*(3.-2.*x); };
            auto b=run(to);
            const double weight=ease(ease(mix));
            return {a[0]*(1.-weight)+b[0]*weight,a[1]*(1.-weight)+b[1]*weight};
        }
        return blend(a,run(to));
    }
};

// The digit histogram branches on sub-ulp differences in the input.
// Use the same ordered fit for the test host and verify its factor
// against the inverse power at the three design points. Exercise
// filter stability and the full response separately in the DSP tests.
struct SpeakerFit {
    double a[2][5]{}, memory[2][2][2]{};
    void setup(double scale,double f,double q) {
        *this=SpeakerFit{};
        auto sq=[](double x){return x*x;};
        auto cube=[](double x){return x*x*x;};
        const double k=tan(M_PI*f)/scale, z=sq(k/tan(M_PI*.5/scale));
        const double t=cube(z)/(q*q);
        double h[3]={.085,.32,.445},r[3],value[3];
        for(int j=0;j<3;++j){
            double u=tan(M_PI*h[j])/tan(M_PI*f);
            r[j]=sq(tan(M_PI*h[j]/scale)/k);
            value[j]=(1.+sq(q*(u-1./u)))*sq((1.-z*r[j])/q)-1./r[j]-t*cube(r[j]);
        }
        double a0=(value[1]-value[0])/(r[1]-r[0]);
        double a1=(value[2]-value[1])/(r[2]-r[1]);
        double w=(a1-a0)/(r[2]-r[0]), v=a0-w*(r[0]+r[1]), u=value[0]-r[0]*(v+r[0]*w);
        double b=v/3., m=(u*w-4.*t)/3.-b*b;
        double c=(4.*v*t-u*u*t-w*w)*.5+b*(1.5*m+.5*b*b);
        double disc=c*c+cube(m);
        double root=sqrt(fabs(m));
        double sum=b+(disc>0. ? cbrt(-c+sqrt(disc))+cbrt(-c-sqrt(disc))
            : 2.*root*cos(acos(std::clamp(-c/cube(root),-1.,1.))/3.));
        double d=.5*(sum+sqrt(fmax(0.,sum*sum-4.*t))),e=t/d;
        double difference=copysign(sqrt(fmax(0.,u*u+4.*(sum-v))),u*sum-2.*w);
        double linear[]={(u+difference)*.5,(u-difference)*.5};
        for(int j=0;j<3;++j){
            double x=r[j];
            double power=(1.+x*(linear[0]+d*x))*(1.+x*(linear[1]+e*x))*q*q/(x*sq(1.-z*x));
            double a=tan(M_PI*h[j])/tan(M_PI*f);
            if(!(fabs(power/(1.+sq(q*(a-1./a)))-1.)<1e-8))std::abort();
        }
        for(int j:{0,1}) {
            double p=linear[j],radius=sqrt(j?e:d),*s=a[j];
            if(j && radius<k*k*sqrt(std::numeric_limits<double>::epsilon())){
                double pole=sqrt(fmax(0.,p));
                if(pole==0.){s[0]=1.;continue;}
                s[0]=s[1]=k/(k+pole);s[3]=(k-pole)/(k+pole);
                continue;
            }
            double damping=k*sqrt(p+2.*radius), norm=1./(k*k+damping+radius);
            s[0]=(j?k*k+z:k/q)*norm;
            s[1]=j?2.*(k*k-z)*norm:0.;
            s[2]=j?s[0]:-s[0];
            s[3]=2.*(k*k-radius)*norm;
            s[4]=(k*k-damping+radius)*norm;
        }
    }
    double run(int ch,double input){
        for(int i:{0,1}){
            double *s=a[i], *m=memory[ch][i];
            double out=s[0]*input+m[0];
            m[0]=input*s[1]-out*s[3]+m[1];
            m[1]=input*s[2]-out*s[4];
            input=out;
        }
        return input;
    }
};

// Check a rational visit schedule against the original clipper
// arithmetic. Solve the causal projection by elimination instead of the
// triangular factorization used by the realtime implementation.
struct ClipClock {
    using Frame=std::array<double,2>;
    int phases=1, steps=1;
    Frame history[16]{}, values[17]{};
    double weights[16][16]{};
    bool started=false, pad=false;
    explicit ClipClock(double rate, bool cascade=false, int limit=75) {
        const double ratio=rate/44100.;
        auto choose=[&](int count, double tolerance) {
            double error=1.e6;
            for(int q=1;q<=count;++q) {
                int p=int(round(q*ratio));
                if(p>limit) break;
                double diff=fabs(double(p)/q-ratio);
                if(diff<error) {phases=p;steps=q;error=diff;}
                if(diff<ratio*tolerance) break;
            }
        };
        choose(17,.001);
        if(cascade) {
            auto latency=[&] {return int(ceil(6.*phases/steps))+(steps==1?0:8);};
            int saved=latency(), p=phases, q=steps;
            choose(34,.0002);
            if(latency()!=saved) {phases=p;steps=q;}
        }
        pad=(phases+steps-1)/steps<int(ceil(ratio));
        if(cascade || steps==1) return;
        const auto sinc=[=](double d) {
            const double t=d*(2.*M_PI*20000./rate);
            return d==0. ? 1. : sin(t)/t;
        };
        for(int k=1;k<steps;++k) {
            double a[16][17];
            for(int i=0;i<16;++i) {
                for(int j=0;j<16;++j) a[i][j]=sinc(i-j)+(i==j ? .0001 : 0.);
                a[i][16]=sinc(i-(1.-double(k)/steps));
            }
            for(int j=0;j<16;++j) {
                double pivot=a[j][j];
                for(int t=j;t<=16;++t) a[j][t]/=pivot;
                for(int i=0;i<16;++i) if(i!=j) {
                    double factor=a[i][j];
                    for(int t=j;t<=16;++t) a[i][t]-=a[j][t]*factor;
                }
            }
            double sum=0.;
            for(int j=0;j<16;++j) sum+=(weights[k-1][j]=a[j][16]);
            for(double &gain:weights[k-1]) gain+=(1.-sum)/16.;
        }
    }
    void record(double left,double right) {
        for(int j=15;j>0;--j) history[j]=history[j-1];
        values[steps-1]=history[0]={left,right};
        if(started) for(int k=0;k<steps-1;++k) for(int ch:{0,1}) {
            double value=0., peak=0.;
            for(int i=0;i<16;++i) {
                value+=history[i][ch]*weights[k][i];
                peak=std::max(peak,fabs(history[i][ch]));
            }
            values[k][ch]=std::clamp(value,-peak,peak);
        }
        started=true;
    }
};

struct PitchFeedback {
    double p[5]{}, memory{};
    double delayed(double input,double rate) {
        for(int i=4;i>0;--i)p[i]=p[i-1];
        p[0]=input;
        double delay=rate/44100.-1., f=delay-floor(delay);
        int i=int(delay);
        if (f<1./64.) {
            memory=0.;
            return (1.-f)*p[i]+f*p[i+1];
        }
        double a=(1.-f)/(1.+f);
        double y=p[i]*a+memory;
        memory=p[i]-a*y;
        return y;
    }
};


// Compare the native alternating filter against a separate direct-form
// allpass realization. The original poles retain two physical periods.
struct PhaseDelay {
    double x[16]={}, y[3]={};
    double a[3]={}, b[4]={};
    int whole=-1;
    void fit(double rate,int ticks) {
        double age=rate*ticks/44100.;
        whole=int(age);
        double f=age-whole;
        if (f<1./1024.) { b[0]=1.-f; b[1]=f; return; }
        whole=std::max(whole-2,0);
        double d=age-whole;
        if(d<2.) {
            const double angle=2.*M_PI*19000./rate;
            const double t=sin(angle)/tan(angle*d*.5);
            const double slope=(2./d-t)/(1.-cos(angle));
            a[0]=b[1]=2.*(2./d-slope)/(slope+1.);
            a[1]=b[0]=(slope-1.)/(slope+1.);
            b[2]=1.;
        } else {
            auto equation=[&](double hz) {
                double w=M_PI*hz/rate,t=tan(w);
                double u=sin(w*d)/t,v=-cos(w*d);
                return std::array<double,3>{u,v,(u+d*v)/(t*t)};
            };
            auto u=equation(14800.), v=equation(19700.);
            double den=u[0]*v[1]-v[0]*u[1];
            double p=(u[2]*v[1]-v[2]*u[1])/den;
            double q=(u[0]*v[2]-v[0]*u[2])/den;
            double norm=1.+d+p+q;
            a[0]=b[2]=(3.+d-p-3.*q)/norm;
            a[1]=b[1]=(3.-d-p+3.*q)/norm;
            a[2]=b[0]=(1.-d+p-q)/norm;
            b[3]=1.;
        }
    }
    double update(double input,double amount,double rate,int ticks=2) {
        if(whole<0) fit(rate,ticks);
        for(int j=15;j>0;--j)x[j]=x[j-1];
        double past=whole>0 ? b[0]*x[whole] : 0.;
        for(int j=0;j<3;++j) past+=b[j+1]*x[whole+j+1]-a[j]*y[j];
        double k=1.-amount;
        if(amount<.00002) {
            double t=1.-amount/.00002;
            k*=1.-t*t/128.;
            if(fabs(past)<1.e-30)past=0.;
        }
        const double now=whole==0 ? b[0] : 0.;
        x[0]=ticks==1 ? input : (input*amount+k*past)/(1.-k*now);
        y[2]=y[1];y[1]=y[0];y[0]=past+now*x[0];
        double out=ticks==1 ? y[0] : x[0];
        if(amount<.00002) {
            double t=1.-amount/.00002,keep=1.-t*t/128.;
            for(int i=0;i<3;++i){x[whole+i]*=keep;y[i]*=keep;}
        }
        return out;
    }
};

// Retain the exact center code. Only its slope comparisons read a
// fractional neighbor. Shift the short histories explicitly in the
// reference to check the plug-ins' circular delays.
struct CodeNeighbors {
    double raw[8]{}, past[8]{}, center=0., older=0., following=0.;
    int count=0;
    bool ready=false;
    double push(double x,double rate) {
        const double span=rate/44100.;
        const int d=int(ceil(span));
        const double t=d-span;
        for (int j=7;j>0;--j) { raw[j]=raw[j-1]; past[j]=past[j-1]; }
        raw[0]=x;
        center=raw[d];
        following=raw[d-1];
        older=past[d]+(past[d-1]-past[d])*t;
        past[0]=center;
        if (count<8) ++count;
        ready=count>d;
        return raw[0]+(raw[1]-raw[0])*t;
    }
    void feedback(double middle,double code,double rate,double &error) {
        past[0]=middle;
        if (rate==44100.) {
            error += code;
            error -= following;
        } else {
            double pole=pow(.875,44100./rate);
            error = pole*error + ((1.+pole)/1.875)*(center-following)
                  + ((1.-pole)/.125)*(code-middle);
        }
    }
};

struct TimedHistory {
    std::vector<double> data;
    double read(double age) const {
        if(age == 0.) return data.back();
        int i = std::max(1, int(age));
        auto at = [&](int n) {
            return n >= int(data.size()) ? 0. : data[data.size()-1-n];
        };
        double x = age-i;
        if (x == 0.) return at(i);
        return at(i-1)*(-x*(1.-x)*(2.-x)/6.)+
               at(i)*((1.+x)*(1.-x)*(2.-x)*0.5)+
               at(i+1)*((1.+x)*x*(2.-x)*0.5)-
               at(i+2)*((1.+x)*x*(1.-x)/6.);
    }
    // Interpolate the trigonometric polynomial directly by products.
    struct Grid {
        int start[127]{};
        double w[127][7]{};
        double rate{}, design{};
        void set(double Hz, double reference) {
            if (Hz == rate && design==reference) return;
            design=reference;
            rate = Hz;
            const double omega = M_PI*5120./Hz;
            for (int i = 0; i <= 126; ++i) {
                double age=i*(Hz/design);
                start[i]=std::max(0,int(age)-3);
                for(int j=0;j<7;++j){
                    double a=1.;
                    for(int k=0;k<7;++k) if(k!=j)
                        a*=sin(omega*(age-start[i]-k))/sin(omega*(j-k));
                    w[i][j]=a;
                }
            }
        }
    };
    // Build each averaging stencil once from the direct sine products.
    // Only the *time* of a tap is interpolated, never the stage depth.
    double averageTap(int i,double rate, bool exactMoments=false) const {
        if(i<0 || i>20) std::abort();
        struct Row {
            double hz{}, weights[17]{}, shift{}, balance{};
            int first{};
        };
        static Row rows[21];
        Row &row=rows[i];
        if (row.hz!=rate) {
            row={};
            row.hz=rate;
            const double age=double(i)*(rate/44100.);
            row.first=std::max(0,int(age)-8);
            auto fit=[&](int h,double gain){
                if(!gain)return;
                const double step=M_PI*19620./(h*rate);
                int start=std::max(0,int(age)-h);
                for(int j=0;j<=2*h;++j){
                    double value=gain;
                    for(int k=0;k<=2*h;++k) if(j!=k)
                        value*=sin((age-start-k)*step)/sin((j-k)*step);
                    row.weights[start+j-row.first]+=value;
                }
            };
            const double a=std::clamp((50000.-rate)/2000.,0.,1.);
            const double b=std::clamp((rate-56000.)/8000.,0.,1.);
            const double mid=std::clamp((56000.-rate)/6000.,0.,1.);
            fit(8,a);fit(6,mid-a);fit(4,1.-mid-b);fit(3,b);
            row.shift=age;
            row.balance=1.;
            for(int j=0;j<17;++j){
                row.shift-=(j+row.first)*row.weights[j];
                row.balance-=row.weights[j];
            }
        }
        double sum=0.;
        for(int k=0;k<17 && k+row.first<int(data.size());++k)
            sum+=row.weights[k]*data[data.size()-1-k-row.first];
        if(exactMoments){
            const double derivative[]={-1.,-4.,-5.,0.,5.,4.,1.};
            sum+=row.balance*data.back();
            for(int j=0;j<7 && j<int(data.size());++j)
                sum+=derivative[j]*data[data.size()-1-j]*row.shift/32.;
        }
        return sum;
    }
    double audio(int i,double Hz,double reference=44100.) const {
        if(i<0 || i>126)std::abort();
        static Grid grid;
        grid.set(Hz,reference);
        double x=0.;
        for (int k=0;k<7;++k){
            int j=grid.start[i]+k;
            if(j<int(data.size())) x+=grid.w[i][k]*data[data.size()-1-j];
        }
        return x;
    }
    // Slew monitor only. Fit the power of the finite difference at
    // DC and two tones, or solve for the complex delay at 18 kHz.
    double slew(double input,double rate) {
        data.push_back(input);
        const double d=rate/44100.;
        if (d==floor(d)) return read(d);
        if (d<2.) {
            const double lo=M_PI*12200./rate, hi=M_PI*19250./rate;
            const double u=sin(lo)*sin(lo), v=sin(hi)*sin(hi);
            const double p=sin(lo*d)*sin(lo*d)/u, q=sin(hi*d)*sin(hi*d)/v;
            double dc=d*d;
            double edge=dc*(1.-u)*(1.-v)/(u*v)+p*(1.-v)/(u*(u-v))+q*(1.-u)/(v*(v-u));
            double middle=(d-sqrt(fmax(0.,edge)))/2., sum=d-middle;
            double diff=sqrt(fmax(0., (p-pow(middle+sum*cos(2.*lo),2))/pow(sin(2.*lo),2)));
            double a=(sum+diff)*.5, c=(sum-diff)*.5;
            return input*(1.-a)+read(1)*(a-middle)+read(2)*(middle-c)+read(3)*c;
        }
        int k=int(d);
        double w=M_PI*36000./rate, f=d-k;
        // Center the four taps on k+1/2. The even part is
        // constrained by DC, the odd part by the first moment.
        double outer=(cos((f-.5)*w)-cos(w*.5))/(cos(w*1.5)-cos(w*.5));
        double odd=(sin((f-.5)*w)-(2.*f-1.)*sin(w*.5))/(sin(w*1.5)-3.*sin(w*.5));
        double inner=1.-outer, other=2.*f-1.-3.*odd;
        // The monitor's rounding feedback can change a whole output
        // code at an ulp. Verify each coefficient against this independent
        // even/odd solution, then accumulate in signal-path order.
        double s=sin(w), c=cos(w), norm=2.*(c-1.);
        double b=(sin(w*f)/s-f)/norm;
        double a=(cos(w*f)-1.+f*(1.-c))/norm-b*c;
        const double weights[]={a,1.-f-2.*a+b, f+a-2.*b,b};
        const double check[]={outer-odd,inner-other,inner+other,outer+odd};
        for(int i=0;i<4;++i) if(fabs(weights[i]*2.-check[i])>1e-12) std::abort();
        return weights[0]*read(k-1)+weights[1]*read(k)+weights[2]*read(k+1)+weights[3]*read(k+2);
    }
    double push(double input,double age) {
        data.push_back(input);
        return read(age);
    }
    template<class Sample>
    static double fractional(double age,double scale,Sample at,bool moving=false) {
        if (age==floor(age)) return at(int(age));
        const double omega=M_PI*5120./(44100.*scale);
        int start=std::max(0,int(age)-3);
        double sum=0.,slope=0.,moment=0.;
        const double derivative[]={-1.,-4.,-5.,0.,5.,4.,1.};
        for (int i=0; i<7; ++i) {
            double w=1.;
            for (int j=0;j<7;++j) if (i!=j)
                w*=sin(omega*(age-start-j))/sin(omega*(i-j));
            const double sample=at(start+i);
            sum+=w*sample;
            moment+=i*w;
            slope+=sample*derivative[i];
        }
        return moving ? sum+slope*(age-start-moment)/32. : sum;
    }
    double head(double age,double scale) const {
        return fractional(age,scale,[&](int i){return read(i);});
    }
    // Evaluate each Lagrange product independently of the Rust recurrence.
    // Small delays cannot borrow future frames from the recording.
    template<class Sample>
    static double precise(double age,double scale,Sample at) {
        if (age==floor(age)) return at(int(age));
        const double rate=scale*44100.;
        const int n = rate>=70000. ? 7 : age<8. ? 11 : 25;
        const double step = M_PI*(n==7 ? 6400. : n==11 ? 3900. : 1625.)/rate;
        const int first=std::max(0,int(age)-n/2);
        double numer[25],denom[25];
        for(int j=0;j<n;++j) {
            numer[j]=sin(step*(age-first-j));
            denom[j]=sin(step*j);
        }
        double sum=0.,moment=0.,slope=0.;
        const double derivative[]={-1.,-4.,-5.,0.,5.,4.,1.};
        for(int i=0;i<n;++i) {
            double a=1.,b=1.;
            for(int j=0;j<n;++j) if(i!=j) {
                a*=numer[j];
                b*=i>j ? denom[i-j] : -denom[j-i];
            }
            double w=a/b,x=at(first+i);
            sum+=x*w;
            moment+=i*w;
            if(abs(i-n/2)<=3)slope+=x*derivative[i-n/2+3];
        }
        return sum+slope*(age-first-moment)/32.;
    }
    double preciseHead(double age,double scale) const {
        return precise(age,scale,[&](int i){return read(i);});
    }
    double curved(double delay,double scale) const {
        double n = floor(delay), f = delay-n;
        auto get=[&](double age){ return preciseHead(age*scale,scale); };
        double a=get(n), b=get(n+1.), c=get(n+2.), d=get(n+3.);
        double q=((a-b)-(b-c))/50., r=((b-c)-(c-d))/50.;
        return a*(1.-f) + b + c*f - (q*(1.-f)+r*f);
    }
    double hullPrevious[3][2]{};
    double hull(double input,double age) {
        data.push_back(input);
        const double w=2.*M_PI/(3.*age);
        auto tap=[&](int id) {
            const double lag=(id+1)*age;
            double x;
            auto &p=hullPrevious[id];
            if (lag==floor(lag)) x=read(lag);
            else {
                const int n=int(lag)-1;
                const double delay=1.+(lag-floor(lag));
                const double k=(2./delay-sin(w)/tan(delay*w*.5))/(1.-cos(w));
                const double b=(k-1.)/(k+1.), a=2.*(1.-b)/delay-1.-b;
                x=read(n+2)+(read(n+1)-p[0])*a+(read(n)-p[1])*b;
            }
            p[1]=p[0]; p[0]=x;
            return x;
        };
        double recent=input*.5+tap(0)*.5;
        return recent+recent*.125-tap(1)*.0625-tap(2)*.0625;
    }
};

// Higher-order differences of the loss through a nonlinear stage.
// Keep the four C++ derivative intervals fixed as host spacing changes.
struct TimedCompensation {
    TimedHistory history;
    double apply(double dry,double shaped,double scale, int stride=1) {
        return correct(dry-shaped,shaped,scale,stride);
    }
    void skip() { history.data.push_back(0.); }
    double correct(double change,double shaped,double scale,int stride=1) {
        history.data.push_back(change);
        double lane[5],derivative[4];
        for(int j=0;j<5;++j) lane[j]=history.audio(j*stride,44100.*scale);
        for(int i=0;i<4;++i){
            for(int j=0;j<4-i;++j) lane[j]=lane[j+1]-lane[j];
            derivative[i]=lane[0];
        }
        return shaped*(1.+fabs(derivative[1])*0.0618-fabs(derivative[2])*0.05982+fabs(derivative[3])*0.0206);
    }
};

// Restore a co-tuned pair's passband and its level at the nonlinear
// stage. The shelves are inverse filters around that stage.
struct DriveMatch {
    double state[2][2]{}, level[2]{}, step[2]{};
    void tune(double rate,double design,double hz,double& pre,double& post) {
        if(rate==design || hz*2.>=rate || hz<=0.) { *this=DriveMatch{}; return; }
        const double before=pre;
        auto order=[&](double lo,double hi) {
            if(pre<post) {pre=lo;post=hi;} else {pre=hi;post=lo;}
        };
        double d=M_PI*hz/design,h=M_PI*hz/rate;
        if(hz*2.>=design) order(0.541196100146197,1.306562964876377);
        else {
            auto anchor=[&](double ratio) {
                double x=tan(d*ratio)/tan(d),y=tan(h*ratio)/tan(h);
                x*=x;y*=y;
                const double value=(1.+x*(1./(pre*pre)-2.+x))*(1.+x*(1./(post*post)-2.+x));
                return std::array<double,2>{y+1./y,(value-1.-(y*y)*(y*y))/(y*y)};
            };
            const auto a=anchor(0.5),b=anchor(0.8);
            const double sum=(a[1]-b[1])/(a[0]-b[0]);
            const double product=a[1]-sum*a[0]-2.;
            const double disc=sum*sum-4.*product;
            if(disc>=0.) {
                const double low=2.+0.5*(sum+sqrt(disc)), high=2.+0.5*(sum-sqrt(disc));
                if(high>=0.125 && low<=16.) order(1./sqrt(low),1./sqrt(high));
            }
        }
        const double angle=M_PI*hz;
        auto power=[&](double fs,double q) {
            double r=tan(0.8*angle/fs)/tan(angle/fs);
            r*=r;
            return 1.+r*(1./(q*q)-2.+r);
        };
        const double reference=hz>=0.5*design ? 1. : power(design,before);
        const double ratio=power(rate,pre)/reference;
        const double scale=tan(0.8*angle/rate);
        const double a=sqrt(1.125*std::max(1.,ratio)-1.)/scale;
        const double b=sqrt(1.125*std::max(1.,1./ratio)-1.)/scale;
        level[0]=(a-b)/(1.+b);step[0]=2./(1.+b);
        level[1]=(b-a)/(1.+a);step[1]=2./(1.+a);
    }
    double shelf(int side,int ch,double value) {
        if(level[side]==0.) return value;
        auto& z=state[side][ch];
        const double delta=value-z;
        z+=step[side]*delta;
        if(fabs(z)<1.18e-23)z=0.;
        return value+level[side]*delta;
    }
    double before(int ch,double value) {return shelf(0,ch,value);}
    double after(int ch,double value) {return shelf(1,ch,value);}
};


// The oscillator and its random draws use a 44.1 kHz control clock.
// Read the two original integer taps in the full-rate host recording.
struct NativeHead {
    TimedHistory l,r;
    double current[2]{}, previous[2]{}, left{};
    uint32_t seedL{},seedR{};
    bool advance(double a,double b,double rate,uint32_t sl,uint32_t sr){
        l.data.push_back(a); r.data.push_back(b);
        if(l.data.size()==1){ seedL=sl;seedR=sr;return true;}
        left-=44100.;
        if(left>=0.) return false;
        left+=rate;
        return true;
    }
    void move(double a,double b){
        previous[0]=current[0]; previous[1]=current[1];
        current[0]=a;current[1]=b;
        auto draw=[](uint32_t &v){v^=v<<13;v^=v>>17;v^=v<<5;};
        draw(seedL);draw(seedR);
    }
    std::vector<std::array<double,3>> aligned;
    void schedule(double rate,double wet){
        auto position=[&](int i){return current[i]+(previous[i]-current[i])*(left/rate);};
        aligned.push_back({position(0),position(1),wet});
    }
    double read(int ch,double rate)const{
        int lag=rate/44100.==floor(rate/44100.) ? 0 : 7;
        if(int(aligned.size())<=lag)return 0.;
        auto target=aligned[aligned.size()-1-lag];
        double delay=target[ch];
        double d=floor(delay),f=delay-d, k=rate/44100.;
        const auto &history=ch?r:l;
        auto at=[&](double age){
            return history.preciseHead(age,k);
        };
        double out=at(lag+d*k)*(1.-f)+at(lag+(d+1.)*k)*f;
        return history.read(lag)*(1.-target[2])+out*target[2];
    }
};

// For MCI keep the original cubic interpolation at and above 96 kHz.
struct MciHistory : TimedHistory {
    double at(int i,double Hz) const {
        if(Hz>=96000.) return read(i*(Hz/96000.));
        return audio(i,Hz,96000.);
    }
    double body(double x,double Hz) {
        static const auto response=[] {
            std::array<double,62> h{};
            h[0]=1.;
            for (int j=0;j<4;++j) {
                double u=0.,v=0.;
                for (auto &a:h) {
                    const double dv=(a-u+v)*0.4265*0.5;
                    a=u=0.4265*a+(1.-0.4265)*(u+v);
                    v=dv;
                }
            }
            return h;
        }();
        data.push_back(x);
        x=0.;
        for (int i=0;i<62;++i) x+=response[i]*at(i,Hz);
        return x;
    }
    double average(double x,double Hz,bool twice) {
        data.push_back(x);
        double out=(x+at(1,Hz))*0.5;
        if(twice) out=out*0.5+(at(1,Hz)+at(2,Hz))*0.25;
        return out;
    }
};

// Use the original impulse response, including its direct term. Only
// the interval between taps and the transition to a new response change.
template<int N,bool Ease=false>
struct ShortFir {
    MciHistory left, right;
    double weights[N]{}, targets[N]{};
    double a = 0., b = 0.;
    bool loaded = false;
    int remaining = 0, ease = 0;

    template<class Coefficient>
    void render(double &l, double &r, double rate, double x, double y,
                int count, Coefficient coefficient) {
        if (!loaded || x != a || y != b) {
            for (int i = 0; i < N; ++i)
                targets[i] = i < count ? coefficient(i) : 0.;
            const int frames=loaded ? std::max(1,int(rate*0.002)) : 1;
            ease=Ease && !remaining ? frames : 0;
            remaining=frames;
            loaded = true;
            a = x;
            b = y;
        }
        left.data.push_back(l);
        right.data.push_back(r);
        l = r = 0.;
        double step=remaining>1 ? 1./remaining : 0.;
        if(remaining>1 && ease) {
            auto blend=[&](double k){double t=k/ease;return t*t*(3.-2.*t);};
            step=1.-blend(remaining-1)/blend(remaining);
        }
        for (int i = 0; i < N; ++i) {
            if (remaining == 1) weights[i] = targets[i];
            if (remaining > 1) {
                if constexpr (Ease) weights[i] += (targets[i]-weights[i])*step;
                else weights[i] += (targets[i]-weights[i])/remaining;
            }
            if (!weights[i]) continue;
            auto sample = [&](const MciHistory &history){
                if constexpr (N==64)
                    if(i) return (history.at(i*2,rate)+history.at(i*2-1,rate))*0.5;
                return history.read(i*(rate/44100.));
            };
            l += sample(left)*weights[i];
            r += sample(right)*weights[i];
        }
        if (remaining) --remaining;
    }
};

struct MovingHead {
    TimedHistory history;
    double position=0.;
    double sample(double driven,double gain,int length,double scale) {
        history.data.push_back(driven/gain);
        double retain=pow(0.5,1./scale);
        position=fmin(1.,position*retain+fabs(driven*(driven*0.25-0.5))*(1.-retain));
        double offset=fmin(position*length,length-1.);
        int age=int(offset);
        double f=offset-age;
        return (history.read(age*scale)*(1.-f) + history.read((age+1)*scale)*f)*gain;
    }
};

// Solve the implicit bass stage separately from the plug-in. The
// reference iterates to convergence on the bounded comparison inputs.
inline double timedBass(double x,double gain,double scale,double &memory) {
    const double g=fmin(1.,gain), q=(1.-scale)/(1.+scale);
    double prior=memory;
    if(q!=0.) for(int j=0;j<48;j++){
        const double next=(memory+q*g*g*sin(prior-x))/(1.-q*g);
        if (next==prior) break;
        prior=next;
    }
    const double y=prior+g*sin(prior-x);
    memory=y*g-q*prior;
    return y;
}

inline double timedPear(double x, double f, double rate, double &u, double &v) {
    const double q=(44100.-rate)/(44100.+rate);
    double a=q*(1.-f), b=q*f*0.5;
    double numerator=f*x+(1.-f)*(u+v), delta=(x-u+v)*f*0.5;
    double scale=1./((1.-a)*(1.-b)+a*b);
    double sample=((1.-b)*numerator+a*delta)*scale;
    double slew=((1.-a)*delta-b*numerator)*scale;
    u=sample-q*(q*sample+u);
    v=slew-q*(q*slew+v);
    return sample;
}

// Absolute frame numbers and complete histories form a reference for
// the bounded rings and sample-rate-specific filter tables in the plug-ins.
template<int N>
struct ParallelCorrection {
    using Frame = std::array<double,2>;
    using Settings = std::array<double,N>;
    std::vector<Frame> input, wet, dry;
    std::vector<Settings> settings;
    Settings controls{};
    double rate, hz, phase = 0.;
    int half;
    int origin = 0;
    bool highGain=false;

    explicit ParallelCorrection(double r, double clock=44100.) : rate(r), hz(clock),
        half(r==hz ? 0 : (r<hz ? 24 : int(ceil(24.*r/hz)))) {}
    static double weight(double x, bool driven=false) {
        auto make=[](bool driven) {
            // The reference uses the same fitted coefficients as the
            // converter, evaluating the full input history at each tick.
            constexpr double c[]={
                1.9933742613811114,
                -1.0187521523220635,
                -0.23960981853013524,
                0.54873087880192783,
                -0.48704514398778537,
                0.31411436489676314,
                -0.15345961685514548,
                0.048218660583258605,
                0.0021750682827565218,
                -0.015996216612284536,
                0.012934796073134434,
                -0.0063454495349613387,
                0.0019586923945674392,
                -0.00029832457114232006
            };
            const int radius=driven ? 28 : 24;
            std::vector<double> a(radius*1024+2);
            a[0]=1.;
            for(int i=1;i<radius*1024;++i) {
                const double t=M_PI*i/1024., y=cos(t/radius);
                double window=0.42+0.5*y+0.08*cos(t/12.);
                if(driven) {
                    double last=0., older=0.;
                    for(int k=13;k>0;--k) {
                        const double next=2.*y*last-older+c[k];
                        older=last;
                        last=next;
                    }
                    const double factor=(1.+y)*.5;
                    window=(c[0]+y*last-older)*(factor*factor)*(factor*factor);
                }
                a[i]=sin(t)/t*window;
            }
            return a;
        };
        static const auto ordinary=make(false);
        static const auto cascade=make(true);
        const auto& table=driven ? cascade : ordinary;
        const double root=std::round(x);
        if(root!=0. && fabs(x-root)<=64.*std::numeric_limits<double>::epsilon()) return 0.;
        double index=fabs(x)*1024.;
        if(index>=(driven ? 28 : 24)*1024) return 0.;
        int lo=int(index);
        const double u=index-lo;
        double value=table[lo]+(table[lo+1]-table[lo])*u;
        if(driven) {
            const double a=table[abs(lo-1)], b=table[lo], c=table[lo+1], d=table[lo+2];
            value+=u*(u-1.)*((2.-u)*(a-2.*b+c)+(u+1.)*(b-2.*c+d))/6.;
        }
        return value;
    }
    static Frame at(const std::vector<Frame> &v,int count,double step,double center,bool driven=false) {
        Frame value{};
        double total=0.;
        for(int i=0;i<count;++i) {
            double w=weight(i*step-center,driven);
            if(i<int(v.size())) {
                const auto &s=v[v.size()-1-i];
                value[0]+=s[0]*w;
                value[1]+=s[1]*w;
            }
            total+=w;
        }
        return {value[0]/total,value[1]/total};
    }
    bool capture(double &l,double &r,Frame direct,Settings current) {
        input.push_back({l,r});
        settings.push_back(current);
        dry.push_back(direct);
        return tick(l,r);
    }
    bool tick(double &l,double &r) {
        const int n=int(input.size())-1;
        phase = (n-origin)*hz-wet.size()*rate;
        if(half && phase<0.) return false;
        controls=settings[std::max(0,n-half-int(phase>0.))];
        if(half) {
            double base=std::min(rate,hz);
            auto in=at(input,2*half+2,base/rate,half*(base/rate)+phase/rate*(base/hz),highGain);
            l=in[0]; r=in[1];
        }
        return true;
    }
    void output(double &l,double &r,double &dl,double &dr,int ticks=0, bool preDelayed=false) {
        const int n=int(dry.size())-1;
        phase=(n-origin)*hz-(int(wet.size())-1)*rate;
        int align=int(ceil(ticks*rate/hz));
        phase-=align*hz-ticks*rate;
        if(preDelayed)align=0;
        Frame direct=n>=2*half+align ? dry[n-2*half-align] : Frame{};
        double step=std::min(rate,hz)/hz;
        auto result=half ? at(wet,int(ceil((highGain ? 56. : 48.)/step))+2,step,(half*hz-phase)/rate*step,highGain) : wet.back();
        l=result[0]; r=result[1]; dl=direct[0]; dr=direct[1];
    }
};

// Split the integral of a host frame across the two adjacent room periods.
// A dry frame never goes through this sampler.
// The first analysis sample is centered on host frame zero. Keep
// absolute host and detector frame counts independent of callback size.
struct AnalysisClock {
    using Filter = ParallelCorrection<0>;
    std::vector<Filter::Frame> history;
    double frames = 0., mix = 0., current = 0., previous = 0.;
    // Sample the controls at the center of the analysis window.
    std::vector<std::array<double,3>> settings;
    std::array<double,3> at(double rate) const {
        const int lag=rate==44100.?0:int(ceil(24.*rate/44100.))+(mix>0.);
        return settings[settings.size()-1-lag];
    }

    bool tick(double &l, double &r, double rate) {
        if (rate <= 44100.) { mix = 1.; return true; }
        int half = int(ceil(24.*rate/44100.));
        double phase = (double(history.size()) - half)*44100. - frames*rate;
        history.push_back({l,r});
        if (phase < 0.) {
            mix = fmax(0., phase/rate + 1.);
            return false;
        }
        mix = phase/rate;
        ++frames;
        double step = 44100./rate;
        auto sample = Filter::at(history, 2*half+2, step, half*step+mix);
        l = sample[0];
        r = sample[1];
        return true;
    }

    bool tick(double &x, double rate) {
        double right = x;
        return tick(x, right, rate);
    }

    void push(double value) { previous = current; current = value; }
    double output() const {
        return mix == 1. ? current : previous + (current - previous)*mix;
    }
};

// AnalysisClock keeps the received program. Read it at the same time
// as the interpolated gain, allowing one full control interval.
template<size_t N,bool trigger=false>
struct AlignedDetector : AnalysisClock {
    using Gain = std::array<double,N>;
    Gain levels[3]{};
    void record(Gain level) {
        levels[2]=levels[1]; levels[1]=levels[0]; levels[0]=level;
    }
    Gain aligned(double& l, double& r, double rate) const {
        if(rate==44100.) return levels[0];
        int extra=int(ceil(rate/44100.));
        int delay=int(ceil(rate*24./44100.))+extra;
        auto dry=int(history.size())>delay ? history[history.size()-1-delay] : Filter::Frame{};
        l=dry[0]; r=dry[1];
        double age=extra*44100./rate-mix;
        int index=int(age);
        Gain value{};
        for(size_t i=0;i<N;++i)
            value[i]=trigger && levels[index][i]==1. ? 1.
                : levels[index][i]+(levels[index+1][i]-levels[index][i])*(age-index);
        return value;
    }
};

struct WetClock {
    double phase = 0., host = 0., l = 0., r = 0.;
    double histL[8]={},histR[8]={};
    template<class T> bool tick(T& left, T& right, double rate, double freq=44100.) {
        if (host && host != rate) phase *= rate/host;
        host = rate;
        double step = fmin(rate,freq);
        phase += step;
        double carry = fmax(phase-rate,0.);
        l += left*((step-carry)/rate);
        r += right*((step-carry)/rate);
        if (phase < rate) return false;
        phase = carry;
        double x = l, y = r;
        l = left*(carry/rate);
        r = right*(carry/rate);
        left = x;
        right = y;
        return true;
    }
    void push(double left, double right) {
        for (int i=7; i>0; --i) {
            histL[i]=histL[i-1]; histR[i]=histR[i-1];
        }
        histL[0]=left; histR[0]=right;
    }
    template<class T> void smooth(T& left, T& right) {
        if (host == 44100. && phase == 0.) {
            left=histL[0]; right=histR[0]; return;
        }
        const double x=phase/host;
        auto point = [x](const double *s) {
            return (1.-x)*(2.-x)*(s[2]*(1.+x)*0.5-s[3]*x/6.)
                 + (1.+x)*x*(s[1]*(2.-x)*0.5-s[0]*(1.-x)/6.);
        };
        left = point(histL); right = point(histR);
    }
    template<class T> void aligned(T& left, T& right) {
        if (host == 44100.) {
            left=histL[0]; right=histR[0]; return;
        }
        double age=4.-(phase+(host-44100.)*0.5)/host;
        int start=int(age)-2;
        // Evaluate the six Lagrange basis polynomials independently.
        double l=0.,r=0.;
        for (int i=start;i<start+6;++i) {
            double weight=1.;
            for (int k=start;k<start+6;++k) if (k!=i) weight*=(age-k)/(i-k);
            l+=histL[i]*weight;
            r+=histR[i]*weight;
        }
        left=l; right=r;
    }
    template<class T> void output(T& left, T& right, bool direct=true) {
        if (direct && host == 44100. && phase == 0.) {
            left=histL[0]; right=histR[0];
        } else {
            left=histL[1]+(histL[0]-histL[1])*(phase/host);
            right=histR[1]+(histR[0]-histR[1])*(phase/host);
        }
    }
};

// Use absolute write times in the oracle. In Chamber2 a change of lap
// length can cause multiple jumps in the recording long after the edit.
// Keep the full C++ arrays. The post-write cursor is one frame ahead
// of today's input. A read with vibrato adds its offset to that cursor.
struct RoomHeads : SettingFade {
    template<class T,size_t N>
    double read(T (&line)[N],int cursor) const {
        auto at=[&](int length){ return line[(cursor+N-1-length)%N]; };
        return at(a)*(1.-mix)+at(b)*mix;
    }
};

// Independent recording of a NonlinearSpace line in reverse order.
// Its longest predelay is 3659 ticks.
struct ReverseHeads : SettingFade {
    std::array<double,3660> history{};
    size_t pos=0;
    double tap(int ahead=0) const {
        auto at=[&](int d){return history.at((pos+d-ahead)%history.size());};
        const double weight=mix*mix*(3.-2.*mix);
        return at(a)*(1.-weight)+at(b)*weight;
    }
    void write(double value) {
        history.at(pos)=fabs(value)<1.18e-23 ? 0. : value;
        pos=pos ? pos-1 : history.size()-1;
    }
};

// Account for the primary and preview reads from the C++ rings.
// The two stereo lanes share the same cursor and damping fraction.
struct InfinityHead : SettingFade {
    std::vector<double> used;
    template<class T,size_t N>
    std::array<double,2> tick(int& pos,int length,double damping,T (&left)[N],T (&right)[N]) {
        if (used.empty()) used.resize(N);
        follow(length,44100.);
        used.at(pos)=0.;
        std::array<double,2> out{};
        auto spend=[&](int delay,double amount){
            size_t slot=(pos+N-delay)%N;
            auto& total=used.at(slot);
            double gain=fmin(amount,1.-total);
            total+=gain;
            out[0]+=left[slot]*gain; out[1]+=right[slot]*gain;
        };
        auto read=[&](int step,double weight){
            spend(step,(1.-damping)*weight);
            spend(step-1,damping*weight);
        };
        read(a,1.-mix);
        if (b!=a) read(b,mix);
        pos=(pos+1)%N;
        return out;
    }
};

// kRockstar2 has an obligatory first averaging stage. At any distance
// the two adjacent outputs remain current, including on the return trip.
struct StageDistance {
    double value[26] = {};
    ControlRamp control;
    double filter(double x, double request, double rate) {
        double position = control.follow(request,int(0.002*rate));
        int lower = int(position);
        for (double &v : value) {
            x = 0.5*(v+x);
            if (fabs(x)<1.18e-23) x=0.;
            v=x;
        }
        if (lower >= 25) return value[25];
        return value[lower]*(1.-(position-lower))+value[lower+1]*(position-lower);
    }
};

struct PositionHead {
    SettingFade position;
    template<class T,size_t N>
    double read(T (&line)[N], int& cursor, int length, double updates) {
        position.follow(length,updates);
        double a = line[(cursor + N - position.a) % N];
        double b = line[(cursor + N - position.b) % N];
        cursor = (cursor + 1) % N;
        return a*(1.-position.mix)+b*position.mix;
    }
};

struct RoomTape {
    using Frame = std::array<double,2>;
    std::vector<Frame> data;
    std::vector<int64_t> stamps;
    Frame previous{},anchor{};
    int pos=1;
    int64_t now=0, prior=-1;
    double weight=1.;
    SettingFade fade;
    template<class T,size_t N>
    void tick(int& cursor, int delay,T (&left)[N],T (&right)[N],bool recall) {
        if (data.empty()) {
            data.resize(N);
            if (recall) stamps.assign(N,-1);
        }
        data.at(pos)={left[cursor],right[cursor]};
        Frame a,b;
        double mix;
        if (recall) {
            stamps.at(pos)=now++;
            pos=pos>=delay?0:pos+1;
            auto next=stamps.at(pos);
            if (next!=prior+1 && (prior!=-1 || next!=-1)) {
                anchor=previous;
                weight=0.;
            }
            prior=next;
            weight=fmin(1.,weight+500./44100.);
            a=anchor; b=data.at(pos); mix=weight;
        } else {
            fade.follow(delay,44100.);
            a=data.at((pos+N-fade.a)%N);
            b=data.at((pos+N-fade.b)%N);
            pos=(pos+1)%N;
            mix=fade.mix;
        }
        cursor=0;
        left[0]=previous[0]=a[0]*(1.-mix)+b[0]*mix;
        right[0]=previous[1]=a[1]*(1.-mix)+b[1]*mix;
    }
};

struct RoomInput {
    double phase = 0., sumL = 0., sumR = 0., monitor = -1.;
    template<class T> bool tick(T& left, T& right, double rate) {
        const double step = fmin(1.,48000./rate);
        phase += step;
        double carry = fmax(0.,phase - 1.);
        sumL += left * (step - carry);
        sumR += right * (step - carry);
        if (phase < 1.) return false;
        phase = carry;
        double x = sumL, y = sumR;
        sumL = left * carry;
        sumR = right * carry;
        left = float(x);
        right = float(y);
        return true;
    }
    double listen(bool direct, double rate) {
        if (monitor < 0.) monitor = direct ? 1. : 0.;
        const double step = 500. / fmin(48000., rate);
        monitor = direct ? fmin(1.,monitor+step) : fmax(0.,monitor-step);
        return monitor;
    }
    double mix(double dry, double a, double b, double wet) {
        return dry*(1.-wet)+(a+(b-a)*phase)*wet;
    }
};

// The original gain law can stop advancing at the bottom of its range.
// Compare the level reaching the detector with its compression threshold.
// A room return also needs the unattenuated tail and the source level.
struct GainRecovery {
    int quiet = -1;
    double step = 1.;
    void update(double& gain, double observed, double maximum,
                double room = 0., double source = 0.) {
        if (gain >= maximum || observed > 0.25) {
            quiet = -1;
            return;
        }
        if (quiet < 0 && gain <= 1.0 / 32.0) quiet = 0;
        if (quiet < 0) return;
        quiet = room <= 1.0 / 32768.0 ? quiet + 1 : 0;
        if (quiet > 2048./step) {
            const double gap = maximum - gain;
            gain = gap < maximum * 1e-12 ? maximum : maximum - gap * pow(127.0 / 128.0,step);
        } else if (source > 1.0 / 32768.0) {
            gain += gain / 65536.0;
        }
    }
};

// Unbounded per-stage history in the offline reference. Each
// Ultralight allpass uses one common delayed value in both halves.
struct RoomPredelay {
    std::vector<float> history;
    SettingFade tap;
    float process(float input, int samples, bool allpass=false) {
        tap.follow(samples,48000.);
        auto read = [&](int age) {
            if (!age) return input;
            return size_t(age)<=history.size() ? history[history.size()-age] : 0.f;
        };
        float prior=read(tap.a);
        float delayed=prior+(read(tap.b)-prior)*float(tap.mix);
        history.push_back(allpass ? input-delayed*0.5f : input);
        return allpass ? history.back()*0.5f+delayed : delayed;
    }
};

// Offline oracle for rate-compensated lines. Tag each slot with the
// host window of its last complete lap. The active part of that lap
// is still audible even when the tank clock stretches.
struct CompensatedHistory {
    explicit CompensatedHistory(size_t span) : written(span) {}

    template <typename T, size_t N>
    void record(size_t frame, int cursor, int delay, T (&left)[N], T (&right)[N]) {
        // Every compensated tank has a maximum of 11,000 to 16,000
        // writes. A 32,768-frame window covers a full lap at step 1.
        const size_t group = frame / 32768;
        if (cursor >= delay) {
            active = (cursor == previousDelay ? cursor : delay) + 1;
            for (int i = 0; i <= cursor; ++i) written.at(i) = group;
        } else if (cursor + 1 >= active && written.at(cursor + 1) + 1 < group) {
            left[cursor + 1] = right[cursor + 1] = T();
        }
        previousDelay = delay;
    }

    std::vector<size_t> written;
    int active = 0;
    int previousDelay = 0;
};

#define __audioeffect__
using VstInt32 = int32_t;
using VstPlugCategory = int;
using audioMasterCallback = void *;
constexpr int kPlugCategEffect = 1, kVstMaxProgNameLen = 24, kVstMaxParamStrLen = 8,
              kVstMaxVendorStrLen = 64, kVstMaxProductStrLen = 64;
void vst_strncpy(char *, const char *, int) {}
void float2string(float, char *, int) {}
void int2string(int, char *, int) {}
void dB2string(float, char *, int) {}

static float initialRate = 44100;
static bool postRoomDistance = false;
struct AudioEffectX {
    AudioEffectX(audioMasterCallback, int, int) {}
    void setNumInputs(int) {}
    void setNumOutputs(int) {}
    void setUniqueID(unsigned long) {}
    void canProcessReplacing() {}
    void canDoubleReplacing() {}
    void programsAreChunks(bool) {}
    float sampleRate = initialRate;
    float getSampleRate() const { return sampleRate; }
};
using AudioEffect = AudioEffectX;

// A few original constructors initialize only part of their history arrays.
// Give every instance zeroed, suitably aligned storage, as in the Rust port.
template <class T> struct Fixture : T {
    Fixture() : T(nullptr) {
        if constexpr (requires { this->fpdL; }) this->fpdL = 123456789;
        if constexpr (requires { this->fpdR; }) this->fpdR = 987654321;
        if constexpr (requires { this->fpd; }) this->fpd = 123456789;
    }
    static void* operator new(size_t size) {
        if (auto p = std::calloc(1, size)) return p;
        throw std::bad_alloc();
    }
    static void operator delete(void *p) { std::free(p); }
};

template <typename T> void write(FILE *out, const T *data, size_t count = 1) {
    if (std::fwrite(data, sizeof(T), count, out) != count) std::abort();
}
template <typename T> void read(FILE *in, T *data, size_t count = 1) {
    if (std::fread(data, sizeof(T), count, in) != count) std::abort();
}

static std::string testCase;

// AU-only adapters round their inputs before processing. Record that
// distinction even though they share the double-precision file layout.
template <class T>
constexpr bool isAudioUnit = requires(double **input) { T::roundInputs(input, 1); };


// State introduced by a corrected source is usually static in the source
// harness. Keep a separate copy for each audible response, just as for
// the original processor's data members. Evaluate the new route first
// so its starting point precedes this tick on the existing route.
inline int filterLane=0;
inline bool forkFilter=false;
template<class T> struct FilterHistory {
    struct Slot { T value{}; } slot[2]{};
    T& get() {
        if(forkFilter) slot[filterLane]=slot[1-filterLane];
        return slot[filterLane].value;
    }
};

// Only the named filter adapters use this code. Original references are
// rendered by the unwrapped plug-in above every correction.
template<class T,int N,int Modes> struct FilterMenu : T {
    using T::T;
    std::unique_ptr<T> voices[2];
    int live=0;
    MenuFade fade;
    std::array<float,N> values{};
    bool loaded=false;
    void setParameter(int index,float v) {
        if(!loaded) for(int j=0;j<N;j++) values[j]=this->getParameter(j);
        loaded=true;
        T::setParameter(index,v);
        values[index]=v;
    }
    static int select(float v) {
        if constexpr (Modes==2) return v>.5f;
        if constexpr (isAudioUnit<T>) return int(round(float(1.+v*3.)))-1;
        if constexpr (Modes==4) return int(ceil(3.999*v+1e-5))-1;
        return int(v*(Modes-.001));
    }
    template<typename S> void process(S** src,S** dst,int n) {
        if(!voices[0]) voices[0]=std::make_unique<T>(static_cast<T&>(*this));
        if(!loaded) for(int j=0;j<N;j++) values[j]=this->getParameter(j);
        loaded=true;
        const int request=select(values[0]);
        for(int i=0;i<n;i++) {
            const int a=fade.from,b=fade.to;
            fade.advance(request,this->sampleRate);
            if(a>=0 && a!=fade.from) live=1-live;
            bool fork=fade.from!=fade.to && b!=fade.to;
            if(fork) voices[1-live]=std::make_unique<T>(*voices[live]);
            auto run=[&](int lane,int mode) {
                auto& fx=*voices[lane];
                filterLane=lane;
                forkFilter=fork && lane!=live;
                fx.setParameter(0,mode==request ? values[0] : float(mode)/float(Modes-1));
                for(int k=1;k<N;k++) fx.setParameter(k,values[k]);
                S l=src[0][i], r=src[1][i], x=0,y=0;
                S* in[]={&l,&r}; S* out[]={&x,&y};
                if constexpr(std::is_same_v<S,float>) fx.processReplacing(in,out,1);
                else fx.processDoubleReplacing(in,out,1);
                return MenuFade::Frame{x,y};
            };
            MenuFade::Frame second{};
            if(fade.from!=fade.to) second=run(1-live,fade.to);
            auto first=run(live,fade.from);
            auto out=fade.from==fade.to ? first : fade.blend(first,second);
            dst[0][i]=S(out[0]); dst[1][i]=S(out[1]);
        }
    }
    void processDoubleReplacing(double** x,double** y,int n) { process(x,y,n); }
    void processReplacing(float** x,float** y,int n) { process(x,y,n); }
};

template <class T, bool single>
std::string referenceHeader(const char *name, bool upstream) {
    static_assert(!(isAudioUnit<T> && single));
    const char *mode = isAudioUnit<T> ? "au" : single ? "vst32" : "vst64";
    return std::string("AWREF1 ") + mode + (upstream ? " upstream " : " corrected ") + name + "\n";
}

inline double dividerTrigger[2]{};
inline bool guitarSidechain = false;
inline double guitarDetector[2]{};
inline bool gatedStripInput=false;
// Intersect a linear input segment with an opposing constant-slope
// trajectory. Keep the upstream endpoint when there is no reversal.
inline double crossing(double &start,double input,double previous,double bound,double endpoint){
    const double before=start;
    start=input;
    const double velocity=input-before;
    if(fabs(velocity)<=bound)return endpoint;
    const double toward=copysign(bound,velocity);
    const double hit=(previous-before)/(velocity+toward);
    return hit>0. && hit<1. ? previous+toward*(1.-2.*hit) : endpoint;
}

struct MidpointInput {
    std::array<std::vector<double>,2> audio;
    std::vector<float> controls;
    static bool needed(std::string_view name,double rate) {
        return rate<88200. && (name=="Slew" || name=="Sinew" || name=="GuitarConditioner");
    }
    void pair(int channel,double sample,double* result){
        // Full 50-point Kaiser-windowed sinc centered at age 24.5.
        static const auto taps=[]{
            std::array<double,50> weights{};
            double total=0.;
            for(int k=0;k<50;++k){
                const int d=abs(2*k-49);
                const double t=d/49.;
                double window=1.,term=1.;
                for(int i=1;i<=32;++i){
                    term*=8.6*8.6*(1.-t*t)/(4.*i*i);
                    window+=term;
                }
                weights[k]=(d%4==1 ? window : -window)/d;
                total+=weights[k];
            }
            for(auto &w:weights)w/=total;
            return weights;
        }();
        auto &v=audio[channel];
        v.push_back(sample);
        const int n=int(v.size())-1;
        result[0]=0.;
        for(int i=0;i<50 && i<=n;++i)result[0]+=v[n-i]*taps[i];
        result[1]=n>=24?v[n-24]:0.;
    }
    float setting(float p) {
        controls.push_back(p);
        return controls[std::max(0,int(controls.size())-25)];
    }
};

inline bool measureVariMu=false;

// Replay a sample-clocked kernel with complete input and output histories.
// Sampling at t=0 avoids shifting the divider phase or the noise sequence.
struct DesignClock : ParallelCorrection<37> {
    std::string_view effect;
    DistancePoles air[2];
    Frame peak{1.,1.};
    Frame pendingDirect{};
    Frame lastGolden{};
    Frame golden(Frame converted){
        const int i=int(input.size())-1-2*half;
        if(i<0)return {};
        const double step=pow(double(1.f-float(settings[i][0])),4.)/((1./44100.)*rate);
        for(int ch=0;ch<2;++ch){
            const double dry=input[i][ch], prior=i?input[i-1][ch]:0.;
            const double demand=fmax(fabs(dry-lastGolden[ch]),fabs(dry-prior));
            double weight=step>0.?std::clamp(2.*demand/step-1.,0.,1.):1.;
            double target=weight==1.?converted[ch]:dry+(converted[ch]-dry)*weight;
            lastGolden[ch]=std::clamp(target,lastGolden[ch]-step,lastGolden[ch]+step);
        }
        return lastGolden;
    }
    double speed=350., target=-1., chased=-1.;
    double fader(double setting) {
        if(target!=setting) {
            speed=std::min(2500.,2.*speed);
            target=setting;
            if(chased<0.)chased=setting;
        }
        double dt=44100./rate;
        speed=fmax(350.,(speed+100.)*pow(.9999,dt)-100.);
        chased+=(target-chased)*-expm1(-log1p(1./speed)*dt);
        return chased;
    }
    DesignClock(double r,std::string_view name) : ParallelCorrection(r,frequency(name,r)), effect(name) {
        highGain=name=="Edge" || name=="Creature";
        if(highGain && half) half=int(ceil(28.*r/hz));
        origin=half;
    }

    // The last input has zero weight at every phase. Evaluate the
    // original, full-length convolution one host frame earlier by
    // padding that slot with zero, then replacing it on the next call.
    // Dry audio and controls use the same time axis. Leave independent
    // host clocks and the unmodified upstream profile alone.
    bool capture(double &l,double &r,Frame direct,Settings current) {
        if(!half) return ParallelCorrection::capture(l,r,direct,current);
        auto append=[](auto &history,const auto &value) {
            if(history.empty()) history.push_back(value);
            else history.back()=value;
            history.emplace_back();
        };
        append(input,Frame{l,r});
        append(settings,current);
        append(dry,direct);
        return tick(l,r);
    }

    static bool strip(std::string_view name) {
        return name=="ConsoleHChannel" || name=="ConsoleHPre" || name=="ConsoleHBuss" ||
            name=="ConsoleX2Channel" || name=="ConsoleX2Pre" || name=="ConsoleX2Buss" || name=="X2Buss" ||
            name=="ConsoleXChannel" || name=="ConsoleXPre" || name=="ConsoleXBuss";
    }

    static bool amp(std::string_view name) {
        return name=="BigAmp" || name=="MidAmp" || name=="FireAmp" ||
            name=="LilAmp" || name=="LeadAmp" || name=="GrindAmp";
    }

    static int postMix(std::string_view name) {
        if (amp(name)) return 3;
        if (name=="TapeHack2") return 2;
        if (name=="Distortion") return 3;
        if (name=="Nikola") return 1;
        return returnSlot(name);
    }

    static int roomSlot(std::string_view name){
        if(name=="TapeDustFix")return 1;
        if(name=="IronOxide5")return 6;
        if(name=="PitchNasty") return 5;
        if(name=="GlitchShifter") return 4;
        if(name=="TripleSpread") return 2;
        if(name=="kCosmos") return 5;
        if(name=="TakeCare") return 7;
        if(name=="Infinity" || name=="Echojam" || name=="Galactic2") return 3;
        if(name=="Infinity2" || name=="NonlinearSpace" || name=="PitchDelay") return 5;
        if(name=="MatrixVerb") return 6;
        if(name=="Reverb") return 1;
        if(name=="WoodenBox" || name=="WoodenChest") return 2;
        if(name=="Cans") return 4;
        if(name=="CansAW") return 0;
        if(name=="MV" || name=="MV2" || name=="VerbThic" || name=="VerbTiny" || name=="kCathedral3" || name=="kGuitarHall" || name=="kPlate140" || name=="kPlate240" || name=="CreamCoat" || name=="kPlateA" || name=="kPlateB" || name=="kPlateC" || name=="kPlateD") return 4;
        if(name=="kAlienSpaceship" || name=="kStation" || name=="kGuitarHall2" || name=="kCathedral4" || name=="kCathedral5" || name=="kBeyond" || name=="kWoodRoom") return 5;
        if(name=="kCathedral" || name=="kCathedral2") return 0;
        if(name=="ClearCoat") return 1;
        if(name=="CloudCoat") return 2;
        return -1;
    }

    std::vector<Frame> grain;
    double reducerStep{};
    bool tankStarted{};
    ControlRamp liveHost, liveDesign;
    Frame openReduction(double l,double r,const Settings &p,ControlRamp &gain,double hz){
        const double capture=consoleEngagement(1.-fmin(p[0],p[1]));
        const double through=4.*(1.-p[3]*p[3])<=1. ? 1.-consoleEngagement(p[4]) : 0.;
        double g=gain.follow((1.-capture)*through*p[5],int(0.002*hz));
        return {l*g,r*g};
    }
    ControlRamp roomWet,roomDry;
    std::vector<double> roomLevels;
    Frame roomGains(std::string_view name,double p){
        double wet=p,dry=1.-p;
        if(name=="IronOxide5") { wet=2.*p-1.; dry=1.-fmax(0.,wet); }
        const bool squared=name=="kCathedral3" || name=="kGuitarHall" || name=="kPlate140" || name=="kPlate240" || name=="CreamCoat";
        if(name=="PitchDelay" || squared || name=="kPlateA" || name=="kPlateB" || name=="kPlateC" || name=="kPlateD" || name=="kCathedral" || name=="kCathedral2" || name=="ClearCoat" || name=="CloudCoat"){
            wet=fmin(1.,2.*p);
            dry=fmin(1.,2.-2.*p);
            if(squared) wet*=wet;
        }
        if(name=="MatrixVerb" || name=="Reverb") wet=1.;
        if(name=="Cans" || name=="CansAW"){
            static const double seat[]={0.,0.319380,0.395308,0.853204};
            wet=pow(name=="Cans"?p:seat[int(p*3.999)],1.618033988749894848204586);
            dry=1.-wet;
        }
        if(name=="TakeCare" || name=="Echojam" || name=="WoodenBox" || name=="WoodenChest" || name=="Galactic2"){
            dry=pow(1.-p,name=="Galactic2"?4.:2.);
            wet=1.-dry;
        }
        return {roomWet.follow(wet,int(rate*0.002)),roomDry.follow(dry,int(rate*0.002))};
    }

    static int returnSlot(std::string_view name) {
        if(int i=roomSlot(name);i>=0)return i;
        if(name=="ElectroHat" || name=="Disintegrate") return 4;
        if(name=="DeRez2") return 3;
        if(name=="DeRez3" || name=="Pockey" || name=="Pockey2") return 2;
        if(name=="TapeDelay2") return 5;
        if(name=="Dubly"||name=="PhaseNudge") return 1;
        if(name=="Dubly2")return 6;
        if(name=="ToTape5"||name=="ToTape6")return 5;
        if(name=="Chorus" || name=="ChorusEnsemble") return 2;
        if(name=="Ensemble" || name=="Melt") return 3;
        if(name=="Chamber" || name=="kChamberAR") return 4;
        if(name=="Chamber2" || name=="Verbity" || name=="Verbity2" || name=="CrunchCoat"
            || name=="BrightAmbience2" || name=="BrightAmbience3") return 3;
        if(name=="StarChild" || name=="StarChild2") return 2;
        return -1;
    }
    static bool unityCenter(std::string_view name) {
        return name=="DeRez3" || name=="TapeDelay2" || name=="Chamber" || name=="Chamber2" || name=="kChamberAR"
            || name=="Verbity" || name=="Verbity2" || name=="CrunchCoat";
    }

    static bool yFilter(std::string_view name) {
        return name=="YBandpass" || name=="YLowpass" || name=="YHighpass" || name=="YNotch" ||
            name=="YNotBandpass" || name=="YNotLowpass" || name=="YNotHighpass" || name=="YNotNotch";
    }
    static bool zFilter(std::string_view name) {
        return name=="ZBandpass" || name=="ZLowpass" || name=="ZHighpass" || name=="ZNotch" ||
            name=="ZBandpass2" || name=="ZLowpass2" || name=="ZHighpass2" || name=="ZNotch2";
    }
    static bool region(std::string_view name) {
        return name=="XRegion" || name=="ZRegion" || name=="ZRegion2";
    }

    static bool speakerStack(std::string_view name) {
        return name=="ChimeyDeluxe" || name=="ChimeyGuitar" || name=="ChimeyGuitar2" ||
            name=="PointyDeluxe" || name=="PointyDeluxe2" || name=="PointyGuitar" ||
            name=="PunchyDeluxe" || name=="PunchyDeluxe2" || name=="PunchyGuitar";
    }

    std::array<GainRamp,4> regionGains{};
    int regionDirection=-1;
    template<class Values> void regionEndpoint(Values& settings) {
        const double first=settings[1], last=settings[2];
        if(regionDirection<0)regionDirection=first<.5;
        if(settings[3]!=0.)regionDirection=last>first;
        else if((last>first)!=regionDirection) {
            const double alternate=2.*first-last;
            if(alternate>=0. && alternate<=1. && float(alternate)==alternate)
                settings[2]=alternate;
        }
    }
    double hostMix=1., filterMix=1.;
    std::vector<Frame> treble;
    static Frame delayedTreble(const std::vector<Frame> &history,size_t delay,double gain) {
        if (history.size()<delay) return {};
        auto previous=history[history.size()-delay];
        return {previous[0]*gain,previous[1]*gain};
    }

    static bool kalmanBand(std::string_view name) {
        return name=="Wolfbot";
    }

    static bool voiceClip(std::string_view name) {
        return name=="AQuickVoiceClip";
    }

    struct StripGate {
        double span=0., hold=0.;
        bool negative=false;
        double gate(double x,double threshold,double rate) {
            const double step=44100./rate, release=.028331119964586*step;
            if (x>0.) {
                if (negative || !span) span=66.;
                negative=false;
            } else {
                span=std::min(220.,span+step);
                negative=true;
            }
            if (fabs(x)>threshold) {
                const double duration=std::max(1.,span);
                if (hold<1. || (fabs(x)>threshold*1.1 && hold<duration)) hold=duration;
                else hold=std::max(1.,hold-release);
            } else hold=std::max(0.,hold-release);
            if (hold>=1.) return x;
            if (!hold) return 0.;
            return x*hold+copysign(1.-cos(fabs(x)),x)*(1.-hold);
        }
    } stripGate[2];

    struct Charge {
        double target=-1., value=0., weight=0.;
        double follow(double x,double rate) {
            if (target<0.) value=x;
            else if (target!=x) {
                weight=300./(1.+fabs(target-x));
                if (rate!=44100.) weight=1./expm1(log1p(1./weight)*44100./rate);
            }
            target=x;
            if (x!=value) value=(weight*value+x)/(weight+1.);
            return value;
        }
    } charge[2][3];

    SettingFade selectCarrier[2];
    ControlRamp directLevels[2][2];
    GainRamp preampLevels[2][2];
    Frame smoothed(double l,double r,double wet,double dry,double clockRate) {
        auto &ramps=directLevels[clockRate==hz];
        const int n=int(clockRate*.002);
        const double level=ramps[0].follow(wet,n)+ramps[1].follow(dry,n);
        return {l*level,r*level};
    }

    static bool character(std::string_view name) {
        return name=="Apicolypse" || name=="Calibre" || name=="Cider" ||
            name=="Crystal" || name=="Luxor" || name=="Neverland" || name=="Precious";
    }

    // Evaluate the instantaneous transfer without advancing the
    // stored convolution or previous-sample feedback a second time.
    Frame characterDirect(double l,double r,const Settings &p,double clockRate) {
        const int length=int(clockRate*.002);
        auto &ramps=preampLevels[clockRate==hz];
        double color=p[1]*(effect=="Crystal" ? 1.:3.);
        if(effect=="Neverland") color*=.788;
        if(color>1.) color*=color;
        color=sqrt(color);
        double gain=p[2]*3.;
        if(gain>1.) gain*=gain;
        if(effect=="Neverland") gain/=1.+color*.2;
        else {
            const double correction=effect=="Apicolypse" ? -.008 :
                effect=="Cider" ? -.216 : effect=="Crystal" ? -.1695 :
                effect=="Precious" ? -.2095 : .1935;
            gain*=1.+color*correction;
        }
        gain=ramps[0].level(gain,length);
        const double trim=ramps[1].level(p[3],length);
        const double threshold=p[0],hardness=threshold<1. ? 1./(1.-threshold):1e21;
        const double breakup=(1.-threshold/2.)*3.14159265358979;
        auto shape=[&](double x) {
            x*=gain;
            if(fabs(x)>threshold) {
                double angle=fmin((fabs(x)-threshold)*hardness,breakup);
                x=copysign(sin(angle)/hardness+threshold,x);
            }
            return x*trim;
        };
        return {shape(l),shape(r)};
    }

    struct ConsoleTrim {
        GainRamp gain,output,wet;
        int model=-1,quiet=0;
        Frame direct(double l,double r,const Settings &p,double rate) {
            constexpr double inDb[]={-5.2,-6.2,-2.9,-1.1,-5.1,-3.6,-2.3,-2.9};
            constexpr double outDb[]={-.3,.5,-.7,-.6,-.2,.3,.1,.9};
            const int n=int(p[0]*7.999);
            if(n!=model && quiet>=ceil(rate*.001)) {
                gain=output=wet=GainRamp{};
            }
            model=n;
            quiet=fmax(fabs(l),fabs(r))<1.e-8 ? std::min(192,quiet+1):0;
            const int length=int(rate*.002);
            double g=gain.level(pow(10.,inDb[n]/14.)*pow(10.,(p[1]*36.-18.)/14.),length);
            double trim=output.level(pow(10.,outDb[n]/14.)*pow(10.,(p[2]*36.-18.+3.3)/14.),length);
            double mix=wet.level(p[3],length);
            auto shape=[&](double x) {
                double angle=fabs(x*g);
                double limited=copysign(angle>1.57079633 ? 1.:sin(angle),x);
                double y=limited-copysign(1.-cos(fabs(limited)),limited);
                return x*(1.-mix)+y*trim*mix;
            };
            return {shape(l),shape(r)};
        }
    };
    ConsoleTrim consoleTrim[2];

    static bool tape(std::string_view name) {
        return name=="Discontinuity" || name=="Discontapeity" || name=="Tape" || name=="ChromeOxide" || name=="TapeBias" || name=="IronOxideClassic" || name=="IronOxideClassic2" || name=="ToTape7" || name=="ToTape7Mono" || name=="ToTape8" || name=="ToTape8Mono" || name=="ToTape9" || name=="ToTape9Mono";
    }
    static bool minimum96(std::string_view name) {
        return name=="Console0Buss" || name=="Console0Channel" ||
            name=="ConsoleMCChannel" || name=="ConsoleMDChannel" || name=="ResEQ2";
    }

    static double frequency(std::string_view name,double rate) {
        if(name=="GoldenSlew")return 192000.;
        if(name=="Pressure5" || name=="VariMu" || name=="C5RawChannel" || name=="C5RawBuss" || name=="Console5Buss" ||
           name=="Console5Channel" || name=="Console5DarkCh")return 44100.;
        if (name=="Channel4" || name=="Channel5" || name=="Channel6" || name=="Channel7" || name=="Channel8" || name=="Channel9" || name=="ChannelX" || name=="AtmosphereChannel" || name=="AtmosphereBuss" || name=="Desk4" || name=="Huge") return 44100.;
        if (minimum96(name)) return std::max(rate,96000.);
        if (name=="ConsoleMCBuss" || name=="ConsoleMDBuss") return 96000.;
        if (name=="Air3" || name=="Air4" || name=="Stonefire" || name=="Acceleration" || name=="Acceleration2"
            || name=="Smooth" || name=="DubPlate" || name=="PrimeFIR" || name=="ToVinyl4") return 44100.;
        if (name=="Cabs2") return 44100.;
        if (name=="UltrasonX" || name=="Ultrasonic" || name=="UltrasonicLite" ||
            name=="UltrasonicMed" || name=="HypersonX" || name=="Hypersonic") return 96000.;
        if (name=="Shape" || name=="SlewSonic" || name=="Hull" ||
            name=="Distortion" || name=="Nikola") return 96000.;
        if (name=="Console7Buss" || name=="Console7Cascade" || name=="Console7Channel" ||
            name=="Console7Crunch" || name=="Console8BussHype" || name=="Console8BussIn" ||
            name=="Console8ChannelHype" || name=="Console8ChannelIn" || name=="Console8SubHype" ||
            name=="Console8SubIn" || name=="Console8BussOut" || name=="Console8LiteBuss" ||
            name=="Console8ChannelOut" || name=="Console8LiteChannel" || name=="Console8SubOut" ||
            name=="PurestConsole2Buss" || name=="PurestConsole2Channel" || name=="PurestWarm2" ||
            name=="Tube" || name=="Tube2") return 96000.;
        if(name=="TapeDust" || tape(name)) return 44100.;
        if(name=="VerbSixes" || name=="Dattorro" || name=="Suzan" || name=="Donut")return 44100.;
        if(name=="BrightAmbience")return 96000.;
        if(name=="Noise" || name=="Cojones" || name=="TapeFat" || name=="Silhouette" || name=="VoiceOfTheStarship") return 44100.;
        if(name=="DeRez4" || name=="DeRez5" || name=="BitGlitter" || name=="Creature" || name=="DeRez" || name=="DeBez")return 44100.;
        if(name=="Galactic" || name=="Galactic3")return 44100.;
        if(returnSlot(name)>=0 || name=="TapeDelay" || name=="PocketVerbs") return 44100.;
        if (character(name) || name=="BussColors4") return 44100.;
        if (name=="Elation" || name=="Coils" || name=="LRConvolve3") return 44100.;
        if (name=="FatEQ") return 44100.;
        if (name=="Interstage" || name=="ConsoleLABuss") return 44100.;
        if (name=="AngleEQ" || name=="DeNoise" || name=="PearEQ" || name=="PearLiteEQ") return 44100.;
        if (name=="Pear2") return 44100.;
        if (name=="SubTight" || name=="ResEQ") return 44100.;
        if (name=="SmoothEQ2") return 96000.;
        if (name=="Focus") return 44100.;
        if (name=="VoiceTrick" || name=="Capacitor" || name=="Capacitor2") return 44100.;
        if (name=="EQ" || name=="CStrip2" || name=="CStrip") return 44100.;
        if (voiceClip(name)) return 44100.;
        if (name=="Dirt" || name=="Edge" || name=="Coils2" || name=="MackEQ" ||
            name=="Mackity" || name=="Baxandall" || name=="Baxandall2" ||
            name=="Baxandall3" || name=="Biquad2" || name=="BiquadPlus") return 44100.;
        if (name=="AngleFilter" || name=="Preponderant" || name=="Isolator" ||
            name=="Isolator2" || name=="Isolator3") return 44100.;
        if (name=="Parametric" || name=="BiquadStack" || name=="BiquadHiLo" ||
            name=="Exciter" || name=="HipCrush") return 96000.;
        if (kalmanBand(name)) return 44100.;
        if (name=="Highpass" || name=="Lowpass" || name=="Highpass2" || name=="Lowpass2" ||
            name=="Holt" || name=="Holt2" || name=="Kalman" || name=="Weight") return 44100.;
        if (name=="BezEQ" || name=="BezEQ2" || name=="BezEQ3" || name=="BezEQ4") return 44100.;
        if (speakerStack(name)) return 44100.;
        if (yFilter(name) || zFilter(name) || region(name) || name=="XNotch" ||
            name=="ZAcidLowpass" || name=="ZOutputStage") return 44100.;
        if(name=="DustBunny" || name=="HighImpact" || name=="PurestAir")return 44100.;
        if (name=="Loud" || name=="Density2" || name=="MultiBandDistortion" || name=="BassDrive")return 44100.;
        if (name=="Pop" || name=="OrbitKick" || name=="OrbitKickMono") return 44100.;
        if (name=="Deckwrecka" || name=="DubSub2") return 44100.;
        if (name=="DubPlate2" || name=="FromTape") return 44100.;
        if (name=="Distance" || name=="Distance2" || name=="Distance3" || name=="Air" || name=="Energy") return 44100.;
        if (name=="Logical4") return 44100.;
        if (name=="BlockParty") return 44100.;
        if (name=="Slew2") return 44100.;
        if (name=="Aura" || name=="DeHiss" || name=="DeEss" || name=="DeBess" || name=="EverySlew" || name=="PlatinumSlew" || name=="Slew3") return 44100.;
        if (strip(name) || name=="TapeHack2" || amp(name) || name=="CrickBass") return 96000.;
        if (name=="Ultralight" || name=="Ultralight2" || name=="Ultralight3") return 48000.;
        if(name=="kRockstar" || name=="kRockstar2" || name=="VerbSevens")return 48000.;
        if (name=="FastDistance2" || name=="kCyberCity") return 44100.;
        if (name=="ConsoleR" || name=="ConsoleRMono" || name=="MidBump") return 48000.;
        if (name=="ConsoleX3" || name=="ConsoleX3Mono") return 96000.;
        if (name=="Biquad" || name=="BiquadStereo" || name=="BiquadDouble" ||
            name=="BiquadTriple" || name=="BiquadNonLin" || name=="BiquadOneHalf" || name=="XLowpass" || name=="XHighpass" || name=="XBandpass" ||
            name=="BassKit" || name=="FathomFive" || name=="BassAmp" ||
            name=="DubSub" || name=="DubCenter" || name=="DarkNoise" ||
            name=="Texturize" || name=="TexturizeMS" || name=="ToTape5" || name=="ToTape6") return 44100.;
        return rate;
    }

    BypassFade hostBypass, designBypass;
    MenuFade hostMenu,designMenu;
    GainRamp shelves[2][2]{}, directShelf[2]{};
    int shelfPhase=0;
    Frame shelfRecent[3]{};
    double shelfLevel() {
        const int center=int(input.size())-1-half-int(phase>0.);
        Frame value=center>=0 ? input[center] : Frame{};
        auto peak=[](Frame x){return fmax(fabs(x[0]),fabs(x[1]));};
        if(half && center>=-1 && peak(input[center+1])>peak(value)) value=input[center+1];
        auto energy=[](Frame x,Frame y,Frame z) {
            return (y[0]*y[0]-x[0]*z[0]) + (y[1]*y[1]-x[1]*z[1]);
        };
        auto [a,b,c]=shelfRecent;
        shelfRecent[0]=b; shelfRecent[1]=c; shelfRecent[2]=value;
        double level=peak(value)*32768., now=energy(b,c,value);
        if(now>1e-12) level=fmax(level,1.-8.*fabs(energy(a,b,c)/now-1.));
        return level<1. ? level*level*(3.-2.*level) : 1.;
    }
    Frame direct(double l,double r,const Settings &p, BypassFade &fade, double clockRate) {
        if (effect=="Channel4" || effect=="Channel5" || effect=="Channel6" || effect=="Channel7" ||
            effect=="Channel8" || effect=="Channel9" || effect=="ChannelX" ||
            effect=="C5RawBuss" || effect=="C5RawChannel" || effect=="Console5Channel" || effect=="Console5DarkCh" ||
            effect=="Console5Buss" || effect=="AtmosphereChannel" || effect=="AtmosphereBuss") {
            const double gain=effect=="Channel4" ? 1. : effect=="AtmosphereChannel" || effect=="AtmosphereBuss" ? p[0] :
                 effect=="Console5Channel" || effect=="Console5DarkCh" || effect=="Console5Buss" ? -p[0] :
                 effect=="C5RawChannel" || effect=="C5RawBuss" ? -1. : p[2];
            auto through = [&](double x){return gain*(fabs(x)>4.?copysign(8.-16./fabs(x),x):x);};
            if (effect=="Channel9") {
                auto& menu= &fade==&hostBypass ? hostMenu : designMenu;
                return menu.render(int(p[0]*4.999),clockRate,[&](int slot){
                    return slot>=3 ? Frame{} : Frame{through(l),through(r)};
                });
            }
            return {through(l),through(r)};
        }
        if(effect=="GoldenSlew")return {};
        if(effect=="Pressure5")return {l*(1.-p[5]),r*(1.-p[5])};
        if(effect=="VariMu")return {l,r};
        if(effect=="Desk4") return {l*(1.-p[5]),r*(1.-p[5])};
        if(effect=="Huge") return {l*p[0],r*p[0]};
        if (minimum96(effect) || effect=="ConsoleMCBuss" || effect=="ConsoleMDBuss"
             || effect=="PrimeFIR" || effect=="ToVinyl4") return {};
        if (effect=="Air3" || effect=="Air4" || effect=="Stonefire") {
            double air=2.*p[0];
            double gain=(air>1. ? pow(air,4.) : air) * (effect=="Air4" ? 1.-p[3] : 1.);
            if(effect=="Stonefire" && air<1.) gain=1.-pow(1.-air,2.);
            return {l*gain,r*gain};
        }
        if (effect=="Acceleration") return {l,r};
        if (effect=="Acceleration2") return {l*(1.-p[1]),r*(1.-p[1])};
        if (effect=="DubPlate") return {l*0.207,r*0.207};
        if (effect=="Smooth") {
            const double gain=1.+p[2]*((1.+p[0]*p[0]*1.6)*p[1]-1.);
            return {l*gain,r*gain};
        }
        if (effect=="Coils") {
            double gain=1.+p[2]*(cos(2.*p[1]-1.)-1.);
            return {l*gain,r*gain};
        }
        if (character(effect)) return characterDirect(l,r,p,clockRate);
        if (effect=="BussColors4") return consoleTrim[clockRate==hz].direct(l,r,p,clockRate);
        if (effect=="Elation") {
            auto &gains=preampLevels[clockRate==hz];
            double dry=1.-gains[0].level(p[0],int(clockRate*.002));
            double trim=gains[1].level(p[3],int(clockRate*.002));
            return {l*dry*trim,r*dry*trim};
        }
        if (effect=="LRConvolve3") {
            auto& choice=selectCarrier[clockRate==hz];
            choice.follow(int(p[1]>.5),clockRate);
            double level=sqrt(fabs(l)*fabs(r));
            auto mean=[&](int ch){return copysign(level,ch==0 ? l:r);};
            double mono=mean(choice.a)*(1.-choice.mix)+mean(choice.b)*choice.mix;
            return {mono,mono};
        }
        if (effect=="FatEQ") {
            const double gain=p[4]*fmin(1.,2.*p[0]);
            return {l*gain,r*gain};
        }
        if (effect=="Interstage") return {std::clamp(l,-.381966011250105,.381966011250105),std::clamp(r,-.381966011250105,.381966011250105)};
        if (effect=="ConsoleLABuss") {
            double f=std::sqrt(float(p[0]));
            return smoothed(l,r,2.*f*f*f/3.,0.,clockRate);
        }
        if (effect=="AngleEQ") {
            const auto edge=[](double f) {
                const double a=f*(2.-f*f)/(2.-f);
                const double ratio=(a+(1.-a)*f)/(1.+(1.-a)*(1.+f));
                const double depth=3.+32.*f;
                double sum=0.,low=1.;
                const double count=ceilingDepth(depth);
                for (int i=0;i<int(count);++i) {low*=ratio;sum+=low;}
                const double part=count-floor(count);
                sum+=low*ratio*part;
                low+=low*(ratio-1.)*part;
                return Frame{1.-sum/depth,low};
            };
            const auto bottom=edge(pow(p[5],4.));
            double full=edge(p[3])[0]*p[0]*p[0]+bottom[0]*edge(p[4])[1]*p[1]*p[1]
                        +bottom[1]*edge(pow(p[6],4.))[1]*p[2]*p[2];
            return smoothed(l,r,4.*full*(2.*p[7]-1.),fmin(1.,2.-2.*p[7]),clockRate);
        }
        if (effect=="DeNoise") {
            const double mix=p[7], send=consoleEngagement(mix), monitor=1.-send;
            const double wet=send*mix+monitor, dry=send*(1.-mix)-monitor;
            return smoothed(l,r,p[0]==0. ? wet:0.,dry,clockRate);
        }
        if (effect=="PearEQ" || effect=="PearLiteEQ") {
            const double high=pow(sqrt(p[0]+.5),effect=="PearEQ"?9:8);
            return {l*high,r*high};
        }
        if (effect=="Pear2") {
            const double n=ceil(pow(p[2],3.)*16.);
            const double through=pow(fmax(0.0001,p[0]*p[0]),n);
            return smoothed(l,r,(2.*p[3]-1.)*through,fmin(1.,2.-2.*p[3]),clockRate);
        }
        if (effect=="ResEQ") return {l*(1.-p[8]),r*(1.-p[8])};
        if (effect=="SubTight") return {l,r};
        if (effect=="SmoothEQ2") {
            const double t=(p[0]-.5)*2., gain=pow(1.+t*fabs(t)*fabs(t),4.);
            return {l*gain,r*gain};
        }
        if (effect=="Focus") return {l,r};
        if (effect=="VoiceTrick" || effect=="Capacitor" || effect=="Capacitor2") {
            auto &c=charge[clockRate==hz];
            const double low=c[0].follow(p[0]*p[0],clockRate);
            if (effect=="VoiceTrick") {
                double mono=(l+r)*.5*low*low*low;
                return {-mono,mono};
            }
            const bool dynamic=effect=="Capacitor2";
            const double high=c[1].follow(p[1]*p[1],clockRate);
            const double wet=c[2].follow(p[dynamic?3:2],clockRate);
            const double trim=dynamic ? 1.5/cbrt(1.+(1.-p[2])*6.) : 1.;
            double gain=1.-wet+pow(low*(1.-high),3.)*trim*wet;
            return {l*gain,r*gain};
        }
        if (effect=="EQ" || effect=="CStrip") {
            const bool channel=effect=="CStrip";
            const double distance=fmax(1.-p[3],channel ? p[10] : 0.);
            const double gain=fade.follow(1.-consoleEngagement(distance),clockRate)*pow(10.,(p[channel?11:7]*36.-18.)/20.);
            return {l*gain,r*gain};
        }
        if (effect=="CStrip2") {
            const double dry=fade.follow(1.-consoleEngagement(1.-p[5]),clockRate);
            const double gain=p[9]*3., hp=pow(1.-p[6]*p[6],3.);
            const auto drive=[&](double input) {
                const double raw=input*hp*gain, limited=fmax(-1.,fmin(1.,raw));
                const double x=limited*1.2533141373155, s=sin(x*fabs(x))/(x==0.?1.:fabs(x));
                if (gain<2.) {
                    const double mix=fmax(gain-1.,0.);
                    return raw*(1.-mix)+s*mix;
                }
                return s*(3.-gain)+sin(limited*1.57079633)*(gain-2.);
            };
            return {dry*drive(l),dry*drive(r)};
        }
        if(effect=="DustBunny" || effect=="PurestAir")return {l,r};
        if(effect=="BassDrive")return {};
        if(effect=="Density2"){double gain=1.-p[3]+p[2]*p[3];return {l*gain,r*gain};}
        if(effect=="MultiBandDistortion"){
            double dry=0.597*p[7],gain=dry*(p[5]+p[6]+dry)*pow(10.,(p[8]-1.)*48./20.);
            return {l*gain,r*gain};
        }
        if(effect=="Pop" || effect=="Loud" || effect=="HighImpact")return {l*(1.-p[2]),r*(1.-p[2])};
        if(effect=="OrbitKick" || effect=="OrbitKickMono"){double dry=fmin(1.,2.-2.*p[5]);return {l*dry,r*dry};}
        if(effect=="Deckwrecka") {const double gain=1.-double(p[0])*p[0];return {l*gain,r*gain};}
        if(effect=="DubSub2") {const double gain=1.-p[2];return {l*gain,r*gain};}
        if(effect=="DubPlate2") return {};
        if(effect=="FromTape") {const double gain=1.-p[4]+4.*double(p[0])*double(p[3])*double(p[4]);return {l*gain,r*gain};}
        if(effect=="Distance") {const double gain=1.-p[1];return {l*gain,r*gain};}
        if(effect=="Distance2") {const double gain=1.-p[2];return {l*gain,r*gain};}
        if(effect=="Distance3") {const double gain=1.-p[2];return {l*gain,r*gain};}
        if(effect=="Air") {const double gain=1.-p[5]+p[5]*double(p[4]);return {l*gain,r*gain};}
        if(effect=="Energy") return {l,r};
        if(effect=="Logical4") {const double gain=(1.-p[4])+p[4]*pow(10.,(p[3]*40.-20.)/20.)*fmax(0.,2.-sqrt((float(p[1])*float(p[1]))*15.+1.));return {l*gain,r*gain};}
        if(effect=="BlockParty") {const double gain=1.-p[1];return {std::clamp(l,-.999,.999)*gain,std::clamp(r,-.999,.999)*gain};}
        if(effect=="Slew2") return {l,r};
        if(effect=="Aura") {const double gain=1.-p[1];return {l*gain,r*gain};}
        if(effect=="DeHiss") return {l,r};
        if(effect=="DeEss") return {l,r};
        if(effect=="DeBess") {const double gain=1.-p[4];return {l*gain,r*gain};}
        if(effect=="EverySlew") {const double gain=fmin(1.,2.-2.*p[3]);return {l*gain,r*gain};}
        if(effect=="PlatinumSlew") return {};
        if(effect=="Slew3") return {};
        if(tape(effect))return {};
        if(effect=="BrightAmbience")return {l*(1.-p[0]),r*(1.-p[0])};
        if(effect=="Cojones") {
            double dry=1.-p[4]+2.*p[1]*p[3]*p[4];
            return {l*dry,r*dry};
        }
        if(effect=="TapeFat") {
            double dry=fmin(1.,2.-2.*p[0]);
            return {l*dry,r*dry};
        }
        if(effect=="Noise")return {l*(1.-0.01*p[5]),r*(1.-0.01*p[5])};
        if(effect=="Silhouette")return {l*(1.-pow(p[0],5.)),r*(1.-pow(p[0],5.))};
        if (voiceClip(effect)) return {};
        if (effect=="UltrasonX" || effect=="Ultrasonic" || effect=="UltrasonicLite" ||
            effect=="UltrasonicMed" || effect=="HypersonX" || effect=="Hypersonic") return {};
        if (effect=="Console7Buss" || effect=="Console7Cascade" || effect=="Console7Channel" ||
            effect=="Console7Crunch" || effect=="Console8BussHype" || effect=="Console8BussIn" ||
            effect=="Console8ChannelHype" || effect=="Console8ChannelIn" || effect=="Console8SubHype" ||
            effect=="Console8SubIn" || effect=="Console8BussOut" || effect=="Console8LiteBuss" ||
            effect=="Console8ChannelOut" || effect=="Console8LiteChannel" || effect=="Console8SubOut" ||
            effect=="PurestConsole2Buss" || effect=="PurestConsole2Channel" || effect=="PurestWarm2" ||
            effect=="Tube" || effect=="Tube2") return {};
        if(effect=="DeRez4" || effect=="DeRez5" || effect=="DeRez" || effect=="VerbSixes" || effect=="Dattorro" || effect=="Suzan" || effect=="Donut") return {};
        if(effect=="DeBez" || effect=="Creature"){
            double dry=fmin(1.,2.-2.*p[2]);
            return {l*dry,r*dry};
        }
        if(effect=="Galactic" || effect=="Galactic3"){
            double dry=pow(1.-p[effect=="Galactic"?4:5],3.);
            return {l*dry,r*dry};
        }
        if(effect=="PocketVerbs")return {};
        if(effect=="TapeDelay")return {l*pow(p[0],2.),r*pow(p[0],2.)};
        if(int index=returnSlot(effect); index>=0){
            double dry=1.-p[index];
            if(unityCenter(effect)) dry=fmin(1.,2.*dry);
            return {l*dry,r*dry};
        }
        if (effect=="Dirt" || effect=="Edge" || effect=="MackEQ") return {l*(1.-p[4]),r*(1.-p[4])};
        if (effect=="Coils2") return {l*(1.-p[2]),r*(1.-p[2])};
        if (effect=="Baxandall" || effect=="Baxandall3" || effect=="Mackity") return {};
        if (effect=="Baxandall2") {
            if (!half) return {};
            auto lowpass=[](double f,double q){
                const double g=tan(M_PI*fmin(.45,f));
                return g*g/(1.+g/q+g*g);
            };
            double high=pow(10.,(p[0]*48.-24.)/20.), low=pow(10.,(p[1]*48.-24.)/20.);
            double gain=high*(1.-lowpass(.1*high,.4))+low*lowpass(.2/low,.2);
            return {l*gain,r*gain};
        }
        if (effect=="AngleFilter" || effect=="BiquadHiLo") {
            const double dry=effect=="AngleFilter" ? p[3]==0. : 1.-consoleEngagement(p[1]);
            double gain=fade.follow(dry,clockRate);
            return {l*gain,r*gain};
        }
        if (effect=="Preponderant") return {l*(1.-p[4]),r*(1.-p[4])};
        if (effect=="Isolator3") return {};
        if (effect=="Isolator") {
            const bool bypass=p[0]==1. && p[1]==0. && p[2]==1.;
            return bypass ? Frame{l,r} : Frame{l*p[1],r*p[1]};
        }
        if (effect=="Isolator2") {
            const bool bypass=p[0]==1. && p[1]==0. && p[2]==0. && p[3]==1.;
            double gain=p[2]*(1.-p[1]*p[1]);
            return bypass ? Frame{l,r} : Frame{l*gain,r*gain};
        }
        if (effect=="Parametric" || effect=="Exciter" || effect=="BiquadStack") return {l,r};
        if (effect=="HipCrush") return {l*(1.-p[9]),r*(1.-p[9])};
        if (kalmanBand(effect)) return {};
        if (effect=="Highpass" || effect=="Highpass2" || effect=="Weight") return {l,r};
        if (effect=="Lowpass") return {l*(1.-p[2]),r*(1.-p[2])};
        if (effect=="Holt") return {l*(1.-p[4]),r*(1.-p[4])};
        if (effect=="Lowpass2") {
            double gain=1.-p[3]*std::min(1.,4.*p[2]);
            return {l*gain,r*gain};
        }
        if (effect=="Holt2") {
            double gain=1.-p[4]+p[4]*p[3]*std::max(0.,1.-8.*p[2]);
            return {l*gain,r*gain};
        }
        if (effect=="Kalman") {
            double gain=std::min(1.,2.-2.*p[1]);
            return {l*gain,r*gain};
        }
        if (effect=="BezEQ") return {l*pow(2.*p[0],2.),r*pow(2.*p[0],2.)};
        if (effect=="BezEQ2") return delayedTreble(input,size_t(ceil(4094.*rate/hz)),2.*p[0]);
        if (effect=="BezEQ3" || effect=="BezEQ4") {
            double level=pow(p[0]+.5,3.);
            double gain=pow(effect=="BezEQ3" ? (level+3.)*.25 : (level+2.)*.3333333,3.);
            return {l*gain,r*gain};
        }
        if (speakerStack(effect)) return {};
        if (effect=="ZAcidLowpass" || effect=="ZOutputStage") return {};
        if (yFilter(effect)) return {l*(1.-p[5]),r*(1.-p[5])};
        if (region(effect)) return {l*(1.-p[4]),r*(1.-p[4])};
        if (zFilter(effect)) {
            double dry = std::max(0.,1.-4.*pow(p[3],2.));
            return {l*dry,r*dry};
        }
        if (amp(effect)) return {l*p[2]*(1.-p[3]),r*p[2]*(1.-p[3])};
        if (strip(effect) || effect=="CrickBass") return {};
        if (effect=="TapeHack2") return {l*(1.-p[2]),r*(1.-p[2])};
        if (effect=="Distortion") return {l*(1.-p[3]),r*(1.-p[3])};
        if (effect=="Nikola") return {l*(1.-p[1]),r*(1.-p[1])};
        if (effect=="Shape") {
            double dry=1.-fabs(2.*p[0]-1.);
            return {l*dry,r*dry};
        }
        if (effect=="SlewSonic") {
            double dry=pow(fmax(0.,1.-3.*p[1]),2.);
            return {std::clamp(l,-1.,1.)*dry,std::clamp(r,-1.,1.)*dry};
        }
        if (effect=="Hull") {
            double dry=fmin(2.*p[1],1.);
            return {l*dry,r*dry};
        }
        if (effect=="Cabs2") {
            const auto pole=[](double f){ return f+(1.-f)*f*f; };
            const double h=pole(pow(p[1],3.));
            const double high=consoleEngagement(p[1]), low=consoleEngagement(1.-p[0]);
            double gain=1., tap=1.;
            for (int i=0;i<21;++i) { tap*=h; gain-=high*tap/21.; }
            gain*=pow(pole(fmax(0.002,p[0])),13.)*low+(1.-low);
            return {l*gain,r*gain};
        }
        if(effect=="kCyberCity") return {l*(1.-p[2]),r*(1.-p[2])};
        if(effect=="kRockstar2") return {l*(1.-p[4]),r*(1.-p[4])};
        if(effect=="FastDistance2" || effect=="VerbSevens") return {};
        if(effect=="Ultralight" || effect=="Ultralight2" || effect=="Ultralight3"){
            double dry=1.-p[effect=="Ultralight"?5:4];
            if (effect=="Ultralight3") dry*=1.-fmin(1.,8.*p[7]);
            return {l*dry,r*dry};
        }
        if (effect=="MidBump") return {l,r};
        if (effect=="ConsoleR" || effect=="ConsoleRMono" ||
            effect=="ConsoleX3" || effect=="ConsoleX3Mono") return {};
        double dry = 1.-p[3];
        if (effect=="DubSub" || effect=="DubCenter") dry=1.-p[9];

        if (effect=="BiquadNonLin") dry=1.-fmax(0.,2.*p[4]-1.);
        else if(effect.starts_with("Biquad")) {
            const double wet=2.*p[3]-1.;
            int mode=effect=="BiquadStereo" ? int(std::round(float(1.+3.*p[0]))) : int(ceil(3.999*p[0]+0.00001));
            bool pass=mode==4 || mode==(effect=="BiquadOneHalf" ? 1 : 2);
            if (effect=="BiquadPlus") return smoothed(l,r,pass?wet:0.,1.-fabs(wet),clockRate);
            auto& menu= &fade==&hostBypass ? hostMenu : designMenu;
            return menu.render(mode,clockRate,[&](int slot) {
                const bool open=slot==4 || slot==(effect=="BiquadOneHalf" ? 1 : 2);
                const double gain=1.-fabs(wet)+(open ? wet : 0.);
                return Frame{l*gain,r*gain};
            });
        }
        if (effect=="BassKit") dry=1.;
        if (effect=="BassAmp") dry=p[1];
        if (effect=="FathomFive") dry=fmin(1.,2.-2.*p[3]);
        if (effect=="Texturize") dry=1.-pow(p[2],5.);
        if (effect=="TexturizeMS") {
            double m=(l+r)*(1.-pow(p[2],5.));
            double s=(l-r)*(1.-pow(p[5],5.));
            return {(m+s)/2.,(m-s)/2.};
        }
        return {l*dry,r*dry};
    }

    template<class T, class S, size_t N>
    void sample(T &fx, S **src, S **dst,const std::array<float,N> &current) {
        static_assert(N<=37);
        double l = *src[0], r = *src[1];
        Settings p{};
        std::copy(current.begin(), current.end(),p.begin());
        bool chasedInput=effect=="Console5Buss" || effect=="Console5Channel" || effect=="Console5DarkCh" ||
            effect=="AtmosphereBuss" || effect=="AtmosphereChannel";
        if(chasedInput)p[0]=fader(p[0]);
        if constexpr (N==2) if(effect=="TapeDust") {
            // Feeding unity to the unmodified processor cancels the
            // grain and isolates 1/depth. Recover the random term
            // independently from that gain and its alternating sign.
            const int n=int(input.size());
            input.push_back({l,r});
            if(n*44100.>=wet.size()*rate) {
                fx.setParameter(0,current[0]);
                fx.setParameter(1,1.f);
                double x=1.,y=1.,a,b;
                double *src[2]={&x,&y},*dst[2]={&a,&b};
                fx.processDoubleReplacing(src,dst,1);
                double offset=1.+2.*p[0]*p[0];
                double sign=(wet.size()&1)?0.002:-0.002;
                grain.push_back({(1./a-offset)*sign,(1./b-offset)*sign});
                wet.push_back({a-1.,b-1.});
            }
            phase=n*44100.-(int(wet.size())-1)*rate;
            auto level=at(wet,50,1.,(half*44100.-phase)/rate);
            auto noise=at(grain,50,1.,(half*44100.-phase)/rate);
            auto out=[&](double v,int i){return S(v+p[1]*(v*level[i]+(1.-fabs(v))*noise[i]));};
            *dst[0]=out(l,0); *dst[1]=out(r,1);
            return;
        }
        if constexpr (N==4 || N==2) if (effect=="DarkNoise" || effect=="VoiceOfTheStarship") {
            // Independent synthesis. The host signal does not pass
            // through a downsampler or a compensation delay.
            const int n=int(input.size());
            input.push_back({l,r});
            if (n*44100. >= wet.size()*rate) {
                for(size_t j=0;j<N;++j) fx.setParameter(j,j==3 ? 1.f : float(p[j]));
                double a,b;
                double *x[2]={&l,&r},*y[2]={&a,&b};
                fx.processDoubleReplacing(x,y,1);
                wet.push_back({a,b});
            }
            phase=n*44100.-(int(wet.size())-1)*rate;
            auto result=at(wet,50,1.,(half*44100.-phase)/rate);
            const double level=N==2 ? 1. : p[3];
            *dst[0]=S(l*(1.-level)+result[0]*level);
            *dst[1]=S(r*(1.-level)+result[1]*level);
            return;
        }
        const int mix=postMix(effect);
        if (effect=="CStrip") {
            const double threshold=pow(p[7],4.)/3.+.00018;
            if (threshold>.00018) {
                l=stripGate[0].gate(l,threshold,rate);
                r=stripGate[1].gate(r,threshold,rate);
            }
        }
        Frame passthrough=direct(l,r,p,hostBypass,rate);
        if (effect=="Baxandall2") {
            auto gains=p;
            for (int k : {0,1}) {
                directShelf[k].retrace(p[k]);
                gains[k]=float(directShelf[k].follow(p[k],2*int(rate*.002)));
            }
            passthrough=direct(l,r,gains,hostBypass,rate);
        }
        if (effect=="Biquad2") {
            double target=2.*p[4]-1.;
            hostMix=target+(hostMix-target)*pow(1000./1001.,hz/rate);
            passthrough={l*(1.-fabs(hostMix)),r*(1.-fabs(hostMix))};
        }
        if(amp(effect)){
            auto send=[](double x){return fabs(x)>8. ? copysign(16.-64./fabs(x),x):x;};
            l=send(l); r=send(r);
        }
        // Chorus also uses the mix setting to set its modulation and
        // emphasis. Suppress only the final crossfade in that source.
        const bool sendMix=amp(effect) || effect=="Chorus" || effect=="ChorusEnsemble" || effect=="MatrixVerb" ||
            effect=="Reverb" || effect=="Infinity" || effect=="CansAW";
        const int room=roomSlot(effect);
        if(!tankStarted && (effect=="MV" || effect=="MV2") &&
           (fabs(l)>=1.18e-23 || fabs(r)>=1.18e-23)){
            // The first live host controls also govern the pre-ring.
            std::fill(settings.begin(),settings.end(),p);
            tankStarted=true;
        }
        if(effect=="DeRez5") passthrough=openReduction(l,r,p,liveHost,rate);
        if(room>=0){
            auto levels=effect=="TapeDustFix"
                ? Frame{p[room], 1.-p[room]+p[room]/(1.+7.*p[0]*p[0])}
                : roomGains(effect,p[room]);
            passthrough={l*levels[1],r*levels[1]};
            roomLevels.push_back(levels[0]);
        }
        for (bool valid=capture(l,r,passthrough,p);valid;valid=half && tick(l,r)) {
            if (effect=="Baxandall2" || effect=="DubPlate2" || effect=="Baxandall" || effect=="Baxandall3") {
                const int offset=effect=="DubPlate2" || effect=="Baxandall3";
                const double live=effect=="DubPlate2" ? 1. : shelfLevel();
                for(int k : {0,1}) {
                    auto& control=controls[k+offset];
                    auto& pair=shelves[shelfPhase][k];
                    double ceiling=control+.125;
                    if(live<1. && pair.first.target>ceiling)
                        for(auto *r:{&pair.first,&pair.second})
                            if(r->current>ceiling) r->follow(ceiling+(r->current-ceiling)*live,0);
                    if(effect!="DubPlate2") pair.retrace(control);
                    control=float(pair.follow(control,effect=="DubPlate2" ? 44 : 88));
                }
                shelfPhase^=1;
            }
            if (region(effect)) {
                regionEndpoint(controls);
                for(int k=0;k<4;++k) controls[k]=regionGains[k].follow(controls[k],88);
            }
            if constexpr (N>0) for(size_t j=0;j<N;++j) fx.setParameter(j, int(j)==mix && !sendMix ? 1.f : float(controls[j]));
            if (effect=="PointyGuitar" || effect=="PunchyGuitar") {
                int center=int(input.size())-1-half-int(phase>0.);
                guitarSidechain=true;
                for(int j=0;j<2;++j) guitarDetector[j]=input[center][j];
            }
            if constexpr (N==6) if(effect=="Noise")fx.setParameter(4,0.f);
            if constexpr (N==12) if (effect=="CStrip") {
                gatedStripInput=controls[7]!=0.;
                fx.setParameter(7,0.f);
            }
            if (half && (effect=="DeRez" || effect=="DeRez2")) {
                reducerStep=(reducerStep*999.+pow(1.-controls[1],3.)/3.)/1000.;
                if (reducerStep>.0005) {
                    const int head=int(input.size())-1-half;
                    const double radius=std::max(hz,rate/2.);
                    const int first=std::max(0,head-int((radius+phase)/hz));
                    const int last=head+int((radius-phase)/hz);
                    for(int ch : {0,1}){
                        double &sample=ch ? r : l;
                        bool gap=fabs(sample)<reducerStep;
                        for(int i=first;i<=last;++i)
                            if(crushExcitation(input[i][ch])>0.) gap=false;
                        if(gap) sample=0.;
                    }
                }
            }
            if (half && (effect=="FathomFive" || effect=="BassKit" || effect=="BassAmp" ||
                         effect=="DubCenter" || effect=="DubSub")) {
                // The right endpoints of consecutive interpolation
                // brackets partition the raw host input as (prev, head].
                const int head=int(input.size())-1-half;
                const int center=head-int(phase>0.);
                const int prev=head-int((phase+rate)/hz);
                for(int j=0;j<2;++j) {
                    auto at=[&](int i){return i<0 ? 0. : input[i][j];};
                    double &sample=j?r:l;
                    double trigger=sample;
                    if(at(prev)!=0. || at(prev-1)!=0.) {
                        if(at(center)==0. && at(center+1)==0.) trigger=0.;
                    } else {
                        int i=prev+1;
                        while(i<head && at(i)==0.) ++i;
                        if(at(i)==0. || std::signbit(at(i))!=std::signbit(trigger))
                            trigger=at(i);
                    }
                    if(effect=="FathomFive")
                        dividerTrigger[j]=fabs(trigger)<1.18e-23 ? 1. : trigger;
                    else sample=trigger;
                }
            }
            auto clean=effect=="DeRez5" ? openReduction(l,r,controls,liveDesign,hz) : mix>=0 ? Frame{} : effect=="BezEQ2" ? delayedTreble(treble,4094,2.*controls[0]) : direct(l,r,controls,designBypass,hz);
            if (effect=="FatEQ" || effect=="Pressure5") std::swap(clean,pendingDirect);
            if (effect=="BezEQ2") treble.push_back({l,r});
            if (effect=="Biquad2") {
                filterMix=(1000.*filterMix+(2.*controls[4]-1.))/1001.;
                clean={l*(1.-fabs(filterMix)),r*(1.-fabs(filterMix))};
            }
            if constexpr (N == 1) if (chasedInput) {
                fx.setParameter(0, 1.f);
                l*=controls[0];
                r*=controls[0];
            }
            double a, b;
            double *x[2] = {&l,&r}, *y[2] = {&a,&b};
            measureVariMu=effect=="VariMu";
            fx.processDoubleReplacing(x,y,1);
            if(measureVariMu)wet.push_back({a-1.,b-1.});
            else wet.push_back({a-clean[0],b-clean[1]});
            measureVariMu=false;
        }
        double dl,dr;
        const bool ahead=effect=="FatEQ" || effect=="Pressure5" || effect=="ToTape7" || effect=="ToTape7Mono" ||
            effect=="ToTape8" || effect=="ToTape8Mono" || effect=="ToTape9" || effect=="ToTape9Mono";
        const bool clipped=ahead || effect=="Isolator3" || effect=="Console8BussOut" ||
            effect=="Console8LiteBuss" || effect=="X2Buss" || effect=="PointyDeluxe" ||
            effect=="PunchyDeluxe2";
        if(effect=="BezEQ2")output(l,r,dl,dr,4094,true);
        else output(l,r,dl,dr,clipped?1:0);
        if(effect=="GoldenSlew"){auto frame=golden({l,r});*dst[0]=S(frame[0]);*dst[1]=S(frame[1]);return;}
        if(effect=="VariMu"){*dst[0]=S(dl*(1.+l));*dst[1]=S(dr*(1.+r));return;}
        if(mix>=0){
            int i=int(settings.size())-1-2*half;
            double gain=i>=0 ? settings[i][mix] : 0.;
            if(room>=0) gain=i>=0?roomLevels[i]:0.;
            else if(unityCenter(effect)) gain=fmin(1.,2.*gain);
            l*=gain; r*=gain;
        }
        if(effect=="DeRez5" && int(settings.size())<=2*half) l=r=0.;
        if(effect=="PocketVerbs"){
            int i=int(settings.size())-1-2*half;
            if(i>=0){
                double release=8e-5*pow(settings[i][2],3.)*(44100./rate);
                static BypassFade gating;
                const double open=gating.follow(release>0.,rate);
                if(open==0.)peak={1.,1.};
                auto gate=[&](double wet,int ch){
                    double raw=input[i][ch];
                    peak[ch]=fmin(1.,fmax(peak[ch]-release,fabs(2.*raw)));
                    double amount=settings[i][3]*(peak[ch]*open+1.-open);
                    return wet*amount+raw*(1.-amount);
                };
                l=gate(l,0);r=gate(r,1);
            }else l=r=0.;
        }
        if(effect=="Noise"){
            static TimedHistory left,right;
            int i=int(settings.size())-1-2*half;
            double width=i<0 ? 1. : 1.+settings[i][4]*9.;
            auto distance=[&](TimedHistory &side,double sample){
                side.data.push_back(sample);
                double x=0.;
                for(int j=0;j<width;++j)x+=side.averageTap(j,rate)*fmin(1.,width-j)/width;
                return x;
            };
            *dst[0]=S(distance(left,l+dl));
            *dst[1]=S(distance(right,r+dr));
        } else if(postRoomDistance) {
            int i=std::max(0,int(settings.size())-1-2*half);
            float control=float(settings[i][effect=="Ultralight"?6:5]);
            float depth=float(pow(double(control*7.28f),2.));
            int n=int(depth);
            *dst[0]=S(air[0].filter(l+dl,n,depth-n,48000.,rate));
            *dst[1]=S(air[1].filter(r+dr,n,depth-n,48000.,rate));
        } else {
            const auto end=[&](double x){
                if (effect=="BlockParty") return std::clamp(x,-.999,.999);
                if (voiceClip(effect)) return std::clamp(x,-.98,.98);
                if (effect=="Console8BussOut" || effect=="Console8LiteBuss")
                    return std::clamp(x,-0.9549925859,0.9549925859);
                if (effect=="SlewSonic" || effect=="Exciter" || effect=="FatEQ") return std::clamp(x,-1.,1.);
                if (effect=="ConsoleX2Pre" || effect=="ConsoleHPre" || effect=="Air3" || effect=="Air4" || effect=="Stonefire") return std::clamp(x,-16.,16.);
                if(effect=="Tape")return fmin(0.99,fmax(-0.99,x));
                if(effect=="Pressure5"||effect=="ToTape7"||effect=="ToTape7Mono"||effect=="ToTape8"||effect=="ToTape8Mono")return fmin(0.9549925859,fmax(-0.9549925859,x));
                if(effect=="ToTape9"||effect=="ToTape9Mono")return fmin(0.94,fmax(-0.94,x));
                if(effect=="Cans"||effect=="CansAW")return fmin(1.,fmax(-1.,x));
                if(effect=="Galactic2")return fmin(2.,fmax(-2.,x));
                if(effect=="GlitchShifter" || effect=="TripleSpread")return fmin(4.,fmax(-4.,x));
                return x;
            };
            *dst[0] = S(end(l+dl));
            *dst[1] = S(end(r+dr));
        }
    }
};

// Reblock only the corrected profile. Let the original two-pass scanner
// process successive complete windows, independent of the fixture blocks.
// The edited C++ method reads the matching control for each frame.
inline const double *meltdownMix = nullptr;
template<typename Sample> struct MeltdownBlocks {
    std::vector<Sample> input[2], output[2];
    std::deque<std::array<Sample,2>> delay;
    std::vector<double> mix;
    uint64_t frame = 0, window = 1;

    template<typename Run>
    void sample(Sample **src, Sample **dst, double control, uint32_t rate, Run run) {
        const uint64_t span = uint64_t(rate)*256;
        if (!frame) delay.resize((span+44099)/44100);
        for (int ch : {0,1}) input[ch].push_back(*src[ch]);
        mix.push_back(1.-pow(1.-control,3.));
        if (++frame * 44100 >= window * span) {
            const int n = int(mix.size());
            for (auto &buffer : output) buffer.resize(n);
            Sample *a[] = {input[0].data(), input[1].data()};
            Sample *b[] = {output[0].data(), output[1].data()};
            meltdownMix = mix.data();
            run(a,b,n);
            meltdownMix = nullptr;
            for (int j=0;j<n;++j) delay.push_back({b[0][j],b[1][j]});
            for (auto &buffer : input) buffer.clear();
            mix.clear();
            ++window;
        }
        for (int ch : {0,1}) *dst[ch] = delay.front()[ch];
        delay.pop_front();
    }
};

template <class T, uint32_t count, bool single = false>
void render(const char *name, const char *signal, bool upstream, uint64_t mask = 0) {
    std::fprintf(stderr, "%s\n", name);
    auto input = std::fopen((std::string(signal) + "_" + testCase + ".dat").c_str(), "rb");
    bool first = testCase == "0";
    auto output = std::fopen((std::string(name) + ".bin").c_str(), first ? "wb" : "ab");
    if (!input || !output) std::abort();
    static_assert(count <= 64);
    uint32_t cases;
    read(input, &cases);
    if (first) {
        const auto header = referenceHeader<T, single>(name, upstream);
        write(output, header.data(), header.size());
        write(output, &cases);
        constexpr auto size = count;
        write(output, &size);
    }
    uint32_t rate, blocks;
    read(input, &rate);
    read(input, &blocks);
    write(output, &rate);
    write(output, &blocks);
    // Hype caches coefficients in its constructor.
    const std::string_view effect(name);
    DesignClock clock(rate,effect);
    std::unique_ptr<MeltdownBlocks<std::conditional_t<single,float,double>>> melt;
    if (!upstream && effect=="Meltdown") melt = std::make_unique<MeltdownBlocks<std::conditional_t<single,float,double>>>();
    guitarSidechain = false;
    dividerTrigger[0]=dividerTrigger[1]=0.;
    const bool design=!upstream && (rate!=clock.hz || effect=="Baxandall" || effect=="Baxandall2" || effect=="Baxandall3" || effect=="DubPlate2" || effect=="PocketVerbs" || DesignClock::postMix(effect)>=0);
    MidpointInput midpoints;
    const bool halfStep=!upstream && MidpointInput::needed(effect,rate);
    initialRate = halfStep ? 2.*rate : design ? clock.hz : rate;
    postRoomDistance=design && (effect=="Ultralight" || effect=="Ultralight2");
    reference_random::reset();
    auto plugin = std::make_unique<Fixture<T>>();
    reference_random::reset(); // Make TapeDust independent of constructor calls.
    plugin->sampleRate = initialRate;
    if (upstream) mask = 0;
    if (design && DesignClock::region(effect)) mask=1u<<4;
    const bool classic=effect=="Biquad" || effect=="BiquadStereo" || effect=="BiquadDouble" ||
        effect=="BiquadTriple" || effect=="BiquadOneHalf";
    const bool stacked=effect=="BiquadDouble" || effect=="BiquadTriple";
    int classicMode=-1;
    const double duration=effect=="Suzan" ? .000625 :
        (stacked || effect=="BiquadOneHalf" || effect=="BiquadNonLin" || effect=="Donut") ? .004 :
        (effect=="Loud"||effect=="MultiBandDistortion")?0.002:0.001;
    const bool paired=effect=="BezEQ" || effect=="BezEQ2" || effect=="BezEQ3" || effect=="BezEQ4" ||
        effect=="OneCornerClip" || effect=="MultiBandDistortion" ||
        effect=="ConsoleHChannel" || effect=="ConsoleHBuss" || effect=="ConsoleHPre" ||
        effect=="ConsoleXChannel" || effect=="ConsoleXBuss" || effect=="ConsoleXPre" ||
        effect=="ConsoleX2Channel" || effect=="ConsoleX2Buss" || effect=="ConsoleX2Pre" ||
        effect=="Exciter" || effect=="BassAmp" || effect=="Distortion" || effect=="BitGlitter";
    const bool slopeQuantizer=effect=="Dark" || effect=="Beam";
    const bool bypassAtOne=effect=="ConsoleHChannel" || effect=="ConsoleHBuss" || effect=="ConsoleHPre" ||
        effect=="ConsoleX2Channel" || effect=="ConsoleX2Buss" || effect=="ConsoleX2Pre";
    const uint64_t quiet = effect=="CStrip" ? 384 : effect=="CStrip2" ? 192 :
        slopeQuantizer ? mask : effect=="Aura" ? 3 : effect=="ConsoleHBuss" ? 8 :
        effect=="ConsoleX2Buss" ? 256 : effect=="ConsoleHChannel" || effect=="ConsoleHPre" ? (1u<<18) :
        effect=="ConsoleX2Channel" || effect=="ConsoleX2Pre" ? 1024 : effect=="Desk4" ? 8 : effect=="PowerSag" ||
        effect=="BrassRider" || effect=="Compresaturator" ? 2 : 0;
    const uint64_t reversible=effect=="CStrip" ? 2432 : effect=="CStrip2" ? 704 :
        effect=="EQ" ? 136 : effect=="Capacitor" ? 7 :
        effect=="RingModulator" || effect=="RingModulatorMono" ||
        effect=="Vibrato" || effect=="Suzan" || effect=="Dattorro" || effect=="Donut" ? mask :
        classic || effect=="BiquadNonLin" ? 30 : effect=="Biquad2" ? 2 :
        effect=="BeziComp" || effect=="BeziCompMono" ? 2 :
        effect=="Dynamics3" || effect=="Dynamics3Mono" || effect=="PowerSag" || effect=="BlockParty" ? 1 :
        effect=="Desk4" || effect=="EverySlew" ? 4 : effect=="ADClip7" ? 5 :
        effect=="Hypersoft" ? 9 : effect=="Point" ? 7 : effect=="Logical4" ? 8 :
        effect=="StoneFireComp" ? 648 :
        effect=="Flutter" || effect=="Flutter2" || effect=="Distance3" ? 1 :
        effect=="ToTape6" ? 28 : effect=="Disintegrate" ? 9 :
        effect=="CrunchCoat" || effect=="TapeDelay" ? 4 :
        effect=="Melt" ? 3 : effect=="PocketVerbs" || effect=="CloudCoat" ? 2 :
        paired ? mask : effect=="Baxandall" ? 4 : effect=="Baxandall3" || effect=="Stonefire" || effect=="DubPlate2" ? 1 :
        effect=="SmoothEQ" ? 7 : effect=="SmoothEQ2" ? 15 :
        effect=="PointyDeluxe2" ? 1023 :
        effect=="YBandpass" || effect=="YHighpass" || effect=="YLowpass" || effect=="YNotch" ? 38 :
        effect=="ChimeyGuitar" || effect=="ChimeyGuitar2" ? 256 : 0;
    const bool driven = mask && (effect=="Holt" || effect=="Holt2" || effect=="XLowpass" || effect=="XBandpass" ||
        effect=="XHighpass" || effect=="XNotch" || effect=="ZLowpass" ||
        effect=="ZBandpass" || effect=="ZHighpass" || effect=="ZNotch");
    std::array<GainRamp, count> ramps{};
    std::array<double,3> recentInput{};
    std::array<float, count> targets{};
    float last_active_mute{};
    for (uint32_t b = 0; b < blocks; b++) {
        uint32_t frames;
        std::array<float, 64> params;
        read(input, &frames);
        read(input, params.data(), params.size());
        write(output, &frames);
        if constexpr (count > 0) {
            for (uint32_t j = 0; j < count; j++) {
                if (params[j] >= 0) plugin->setParameter(j, params[j]);
                float value = params[j] >= 0 ? params[j] : plugin->getParameter(j);
                targets[j] = value;
                write(output, &value);
            }
        }
        if constexpr(count==5) if (!upstream && effect=="DeBess") {
            mask|=1u<<4;
            targets[4]=targets[4]>.49999 ? 1.f : 0.f;
        }
        if constexpr (count==2) if (!upstream && effect=="SlewSonic") {
            if (targets[1]>0.) last_active_mute=targets[0];
            else targets[0]=last_active_mute;
        }
        std::vector<double> left(frames), right(frames), outL(frames), outR(frames);
        double *in[] = {left.data(), right.data()};
        double *out[] = {outL.data(), outR.data()};
        for (auto p : in) read(input, p, frames);
        // Only the corrected profile opts in. Drive each original processor
        // with independent control ramps. Returning to the requested settings
        // after each block preserves the values read by the fixture writer.
        auto process = [&](auto src, auto dst, auto run) {
            if constexpr (count<=1) if(halfStep){
                for(uint32_t i=0;i<frames;++i){
                    if constexpr(count==1) {
                        float p=float(ramps[0].follow(targets[0],2*int(rate*duration)));
                        plugin->setParameter(0,midpoints.setting(p));
                    }
                    double l[2],r[2],a[2],b[2];
                    midpoints.pair(0,src[0][i],l);
                    midpoints.pair(1,src[1][i],r);
                    double *x[2]={l,r},*y[2]={a,b};
                    plugin->processDoubleReplacing(x,y,2);
                    dst[0][i]=a[1]; dst[1][i]=b[1];
                }
                if constexpr(count==1)plugin->setParameter(0,targets[0]);
                return;
            }
            // A parameterless processor need not even declare setParameter.
            if constexpr (count <= 37) {
                if (mask || design) {
                    using Sample = std::remove_pointer_t<std::remove_pointer_t<decltype(src)>>;
                    if constexpr (count==5) {
                        if (!design && DesignClock::region(effect)) clock.regionEndpoint(targets);
                    }
                    uint64_t classicProjected=0;
                    if constexpr (count==4) {
                        if (classic && frames) {
                            const int mode=effect=="BiquadStereo" ? int(std::round(float(1.+3.*targets[0]))) :
                                int(ceil(3.999*targets[0]+0.00001));
                            const bool changed=classicMode!=mode;
                            classicMode=mode;
                            const double x=fmax(fabs(src[0][0]),fabs(src[1][0]))*32768.;
                            if(x<1.) for(int j : {1,2}) {
                                const double t=targets[j],live=x*x*(3.-2.*x);
                                auto &r=ramps[j];
                                if(!r.first.loaded || r.first.target==t) continue;
                                if(!changed && !(stacked && mode==2 && j==2 && t>r.first.target)) continue;
                                r.retrace(t);
                                classicProjected|=1u<<j;
                                for(auto *stage : {&r.first,&r.second}) {
                                    const double v=stage->current;
                                    double next=t+(v-t)*live;
                                    if(!changed) {
                                        const double response=.01+29.99*v*v*v;
                                        const double step=fmin(t,cbrt(.99/29.99))-v;
                                        next=v+std::clamp(step,0.,v*response/32.)*(1.-live);
                                    }
                                    if(v!=next) stage->follow(next,0);
                                }
                            }
                        }
                    }
                    if constexpr (count==4 || count==5) {
                        if (driven && frames) {
                            constexpr int slot=count==4 ? 1 : 0;
                            auto peak = [&](uint32_t i) { return fmax(fabs(src[0][i]),fabs(src[1][i])); };
                            const double prior = fmax(recentInput[0],recentInput[1]);
                            const double x = fmax(prior,peak(0))*32768.;
                            auto &ramp=ramps[slot];
                            const double target=targets[slot], change=ramp.first.target-target;
                            if (x<1. && (change>1./16. || (count==5 && change< -1./16.))) {
                                const double live=x*x*(3.-2.*x), edge=target+copysign(1./16.,change);
                                for(auto *r : {&ramp.first, &ramp.second})
                                    if ((r->current-edge)*change>0.) r->follow(edge+(r->current-edge)*live, 0);
                            }
                            for(uint32_t i=0;i<frames;++i)
                                recentInput={recentInput[1],recentInput[2],peak(i)};
                        }
                    }
                    if constexpr(count==3) if (mask && effect=="Point") {
                        auto &control=ramps[1];
                        const double target=targets[1], live=consoleEngagement(fabs(target-.5));
                        if (live<1. && control.first.loaded && control.first.target!=target) {
                            for(auto *r : {&control.first,&control.second}) {
                                const double value=target+(r->current-target)*live;
                                if (value!=r->current) r->follow(value,0);
                            }
                        }
                    }
                    if (mask && quiet) {
                        const double prior=fmax(recentInput[1],recentInput[2])*32768.;
                        const double codeFloor=slopeQuantizer ? 8. : effect=="CStrip" ? 64. : 0.;
                        const auto ease=[](double value) { const auto x=std::clamp(value,0.,1.); return x*x*(3.-2.*x); };
                        const double held=ease((prior-codeFloor)/(codeFloor+1.));
                        for(uint32_t j=0;j<count;++j) if (quiet&(uint64_t(1)<<j)) {
                            const double target=targets[j];
                            auto &control=ramps[j];
                            double live=held;
                            if(bypassAtOne && frames) {
                                const double activity=ease(fmax(fabs(src[0][0]),fabs(src[1][0]))*32768.);
                                live*=1.-(1.-activity)*ease(1.-(1.-target)*127.);
                            }
                            if(reversible & (uint64_t(1)<<j)) control.retrace(target);
                            if (live<1. && control.first.loaded && control.first.target!=target) {
                                for(auto *r : {&control.first,&control.second}) {
                                    const double value=target+(r->current-target)*live;
                                    if (value!=r->current) r->follow(value,0);
                                }
                            }
                        }
                        for(uint32_t i=0;i<frames;++i)
                            recentInput={recentInput[1],recentInput[2],fmax(fabs(src[0][i]),fabs(src[1][i]))};
                    }
                    for (uint32_t i = 0; i < frames; ++i) {
                        auto current=targets;
                        if constexpr (count==3 || count==4) {
                            if(effect=="Isolator" || effect=="Isolator2") {
                                const double high=targets[count-2],res=count==4 ? targets[1] : 0.;
                                const double distance=fmax(fmax(1.-targets[0],res),fmax(high,1.-targets[count-1]));
                                current[count-2]=float(high+(1.-high)*(1.-consoleEngagement(distance)));
                            }
                        }
                        for (uint32_t j = 0; j < count; ++j) {
                            if (mask & (uint64_t(1) << j)) {
                                if((reversible & ~quiet & ~classicProjected) & (uint64_t(1)<<j)) ramps[j].retrace(current[j]);
                                current[j]=float(ramps[j].follow(current[j], 2 * int(rate * duration)));
                                if constexpr (count>0) if (!design) plugin->setParameter(j,current[j]);
                            }
                        }
                        classicProjected=0;
                        Sample *a[] = {src[0] + i, src[1] + i};
                        Sample *b[] = {dst[0] + i, dst[1] + i};
                        if constexpr (count==1) {
                            if (melt) {
                                melt->sample(a,b,current[0],rate,run);
                                continue;
                            }
                        }
                        if (design) clock.sample(*plugin,a,b,current);
                        else run(a, b, 1);
                    }
                    if constexpr (count>0) for (uint32_t j = 0; j < count; ++j)
                        if (design || (mask & (uint64_t(1) << j))) plugin->setParameter(j, targets[j]);
                    return;
                }
            }
            run(src, dst, frames);
        };
        if constexpr (single) {
            std::vector<float> a(left.begin(), left.end()), b(right.begin(), right.end());
            std::vector<float> c(frames), d(frames);
            float *src[] = {a.data(), b.data()};
            float *dst[] = {c.data(), d.data()};
            for (int ch = 0; ch < 2; ch++) {
                std::copy_n(src[ch], frames, in[ch]);
                write(output, in[ch], frames);
            }
            process(src, dst, [&](auto x, auto y, int n) { plugin->processReplacing(x, y, n); });
            for (int ch = 0; ch < 2; ch++) std::copy_n(dst[ch], frames, out[ch]);
        } else {
            if constexpr (isAudioUnit<T>) T::roundInputs(in, frames);
            for (auto p : in) write(output, p, frames);
            process(in, out, [&](auto x, auto y, int n) { plugin->processDoubleReplacing(x, y, n); });
            if constexpr (isAudioUnit<T>) T::roundInputs(out, frames);
        }
        for (auto p : out) write(output, p, frames);
    }
    if (std::fclose(input) || std::fclose(output)) std::abort();
}
