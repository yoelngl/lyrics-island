import React from 'react';
import {continueRender, delayRender, Easing, Img, interpolate, staticFile} from 'remotion';

export const C = {ink: '#10172E', cream: '#FFF8EE', sky: '#2B8CFF', palm: '#18B87A', sunset: '#FF7A3D'};
export const HEAD = 'Bricolage, sans-serif';
export const BODY = 'system-ui, "Noto Sans", "Helvetica Neue", Arial, sans-serif';

const fontWait = delayRender('Bricolage Grotesque 800');
const font = new FontFace('Bricolage', `url('${staticFile('bricolage-800.woff2')}') format('woff2')`, {weight: '800'});
font.load().then(() => {
	document.fonts.add(font);
	continueRender(fontWait);
});

/** Geometry the Rust exporter (`export_video_frames`) writes next to each PNG sequence, in canvas px. */
export type Frame = {
	align: number;
	anchor: number;
	expanded: boolean;
	pill: [number, number, number, number];
	shape: [number, number, number, number];
	bubbles: [number, number][];
	card: [number, number];
	track: [number, number, number];
	/** Card transport centres: previous, play/pause, next. */
	buttons: [number, number][];
	title: string;
	pos: number;
	len: number;
};
export type Meta = {w: number; h: number; scale: number; frames: Frame[]};

export const frameOf = (m: Meta, i: number) => m.frames[Math.max(0, Math.min(m.frames.length - 1, Math.round(i)))];
export const seq = (name: string, i: number) => staticFile(`frames/${name}/${String(i).padStart(4, '0')}.png`);

const ease = Easing.inOut(Easing.cubic);
/** Piecewise eased interpolation through `[frame, value]` keys, clamped at both ends. */
export const keys = (f: number, ks: [number, number][]) =>
	interpolate(
		f,
		ks.map((k) => k[0]),
		ks.map((k) => k[1]),
		{extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing: ease},
	);
/** Same for points: `[frame, x, y]`. */
export const path = (f: number, ks: [number, number, number][]): [number, number] => [
	keys(f, ks.map((k) => [k[0], k[1]])),
	keys(f, ks.map((k) => [k[0], k[2]])),
];
export const easeInOutQuad = (p: number) => (p < 0.5 ? 2 * p * p : 1 - (2 - 2 * p) ** 2 / 2);

/** A real-renderer PNG frame at its native pixel size (never scaled, so the UI stays crisp). */
export const Shot: React.FC<{src: string; x: number; y: number; w: number; h: number; style?: React.CSSProperties}> = ({src, x, y, w, h, style}) => (
	<Img src={src} style={{position: 'absolute', left: Math.round(x), top: Math.round(y), width: w, height: h, ...style}} />
);

/** Stylised desktop: flat sky, sea, a sand island with a palm, the sun (or moon), and a top bar with a theme toggle. */
export const Desktop: React.FC<{w: number; h: number; night: number; bar: number}> = ({w, h, night, bar}) => {
	const sea = h * 0.74;
	const ix = w * 0.8;
	const r = h * 0.055;
	return (
		<svg width={w} height={h} style={{position: 'absolute', left: 0, top: 0}}>
			<rect width={w} height={h} fill={C.sky} />
			<circle cx={w * 0.12} cy={h * 0.5} r={r * 1.25} fill={C.sunset} opacity={1 - night} />
			<rect y={sea} width={w} height={h - sea} fill={C.ink} opacity={0.18} />
			{[0.5, 0.58, 0.46].map((x, k) => (
				<rect key={k} x={w * x} y={sea + (h - sea) * (0.3 + 0.22 * k)} width={w * 0.07} height={h * 0.006} rx={h * 0.003} fill={C.cream} opacity={0.45} />
			))}
			<ellipse cx={ix} cy={sea + h * 0.012} rx={w * 0.15} ry={h * 0.06} fill={C.cream} />
			<path
				d={`M ${ix - w * 0.01} ${sea - h * 0.01} Q ${ix + w * 0.004} ${sea - h * 0.13} ${ix + w * 0.03} ${sea - h * 0.24}`}
				stroke={C.ink}
				strokeWidth={h * 0.014}
				strokeLinecap="round"
				fill="none"
			/>
			{[-150, -105, -60, -15, 30].map((a, k) => (
				<ellipse
					key={k}
					cx={ix + w * 0.03}
					cy={sea - h * 0.24}
					rx={h * 0.085}
					ry={h * 0.024}
					fill={C.palm}
					transform={`rotate(${a} ${ix + w * 0.03} ${sea - h * 0.24}) translate(${h * 0.075} 0)`}
				/>
			))}
			<rect width={w} height={h} fill={C.ink} opacity={0.8 * night} />
			<circle cx={w * 0.12} cy={h * 0.5} r={r} fill={C.cream} opacity={night} />
			<circle cx={w * 0.12 + r * 0.45} cy={h * 0.5 - r * 0.25} r={r * 0.85} fill={C.ink} opacity={night * 0.85} />
			<rect width={w} height={bar} fill={C.cream} />
			<rect width={w} height={bar} fill={C.ink} opacity={night} />
			<Toggle x={w - bar * 1.6} y={bar / 2} r={bar * 0.24} night={night} />
			<text x={w - bar * 2.6} y={bar * 0.66} textAnchor="end" fontFamily={BODY} fontWeight={600} fontSize={bar * 0.42} fill={night > 0.5 ? C.cream : C.ink}>
				16:20
			</text>
			<rect x={bar * 0.5} y={bar * 0.28} width={bar * 0.44} height={bar * 0.44} rx={bar * 0.12} fill={night > 0.5 ? C.cream : C.ink} />
		</svg>
	);
};

/** The system's light/dark switch in the top bar: a sun by day, a moon by night. */
const Toggle: React.FC<{x: number; y: number; r: number; night: number}> = ({x, y, r, night}) => (
	<g>
		<g opacity={1 - night}>
			<circle cx={x} cy={y} r={r * 0.62} fill={C.ink} />
			{[0, 45, 90, 135, 180, 225, 270, 315].map((a) => (
				<rect key={a} x={x - r * 0.08} y={y - r * 1.12} width={r * 0.16} height={r * 0.3} rx={r * 0.08} fill={C.ink} transform={`rotate(${a} ${x} ${y})`} />
			))}
		</g>
		<g opacity={night}>
			<circle cx={x} cy={y} r={r * 0.9} fill={C.cream} />
			<circle cx={x + r * 0.45} cy={y - r * 0.3} r={r * 0.75} fill={C.ink} />
		</g>
	</g>
);
/** Top-bar toggle centre for a frame of width `w` and bar height `bar`. */
export const togglePos = (w: number, bar: number): [number, number] => [w - bar * 1.6, bar / 2];

/** The app's cursors: open hand over the movable pill, closed hand while it moves, up-down arrows on its resize edge;
 * the pointing hand over anything clicked (also shown on its own around every click). */
export type CursorKind = 'arrow' | 'pointer' | 'grab' | 'grabbing' | 'resize';
const HAND_PALM = 'M9 20 Q9 14 13 14 L29 14 Q33 14 33 20 L33 30 Q33 40 23 40 L19 40 Q12 40 9 33 Z';
/** Pointing hand, its fingertip at `x, y`; `s` scales it about the fingertip (the press). */
const Pointer: React.FC<{x: number; y: number; size: number; s: number}> = ({x, y, size, s}) => {
	const stroke = {fill: C.ink, stroke: C.cream, strokeWidth: 2.5, strokeLinejoin: 'round' as const};
	return (
		<svg
			width={36 * size}
			height={48 * size}
			viewBox="0 0 36 48"
			style={{position: 'absolute', left: x - 16 * size, top: y - 2 * size, transform: `scale(${s})`, transformOrigin: `${16 * size}px ${2 * size}px`}}
		>
			<rect x={3} y={24} width={7} height={13} rx={3.5} transform="rotate(-35 6.5 30)" {...stroke} />
			<path d="M8 25 Q8 21 12 21 L29 21 Q33 21 33 26 L33 34 Q33 46 22 46 L19 46 Q10 46 8 37 Z" {...stroke} />
			{[[19, 17, 12], [24.5, 18, 11], [29, 20, 9]].map(([fx, fy, fh]) => (
				<rect key={fx} x={fx} y={fy} width={6} height={fh} rx={3} {...stroke} />
			))}
			<rect x={12} y={2} width={8} height={27} rx={4} {...stroke} />
		</svg>
	);
};

const Glyph: React.FC<{kind: Exclude<CursorKind, 'arrow' | 'pointer'>; x: number; y: number; size: number}> = ({kind, x, y, size}) => {
	const stroke = {fill: C.ink, stroke: C.cream, strokeWidth: 2.5, strokeLinejoin: 'round' as const};
	return (
		<svg width={42 * size} height={46 * size} viewBox="0 0 42 46" style={{position: 'absolute', left: x - 21 * size, top: y - 23 * size}}>
			{kind === 'resize' ? (
				<path d="M21 3 L31 15 L25 15 L25 31 L31 31 L21 43 L11 31 L17 31 L17 15 L11 15 Z" {...stroke} />
			) : (
				<g>
					{(kind === 'grab' ? [[10, 4, 16], [16, 1, 19], [22, 2, 18], [28, 6, 14]] : [[10, 10, 10], [16, 9, 11], [22, 9, 11], [28, 11, 9]]).map(([fx, fy, fh]) => (
						<rect key={fx} x={fx - 0.5} y={fy} width={6} height={fh + 6} rx={3} {...stroke} />
					))}
					{kind === 'grab' && <rect x={2} y={17} width={6} height={14} rx={3} transform="rotate(-30 5 24)" {...stroke} />}
					<path d={HAND_PALM} {...stroke} />
				</g>
			)}
		</svg>
	);
};

/** Pointer with a click ring after each frame in `clicks`; `x, y` is the tip (or the hand's centre). Around each click
 * the arrow turns into the pointing hand, which pops in, dips on the press and springs back. */
export const Cursor: React.FC<{f: number; x: number; y: number; clicks: number[]; size?: number; kind?: CursorKind}> = ({f, x, y, clicks, size = 1, kind = 'arrow'}) => {
	if (kind !== 'arrow' && kind !== 'pointer') return <Glyph kind={kind} x={x} y={y} size={size} />;
	const c = clicks.find((k) => f >= k && f < k + 14);
	const p = c === undefined ? 1 : (f - c) / 14;
	const near = clicks.find((k) => f >= k - 10 && f < k + 16);
	const hand = kind === 'pointer' || near !== undefined;
	// Pop in over 3 frames, dip to 0.82 on the press, then a small spring back.
	const appear = near === undefined ? 1 : interpolate(f, [near - 10, near - 7], [0.7, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing: Easing.out(Easing.back(3))});
	const d = c === undefined ? 99 : f - c;
	const press = d < 3 ? interpolate(d, [0, 2], [1, 0.82], {extrapolateRight: 'clamp'}) : d < 12 ? 0.82 + 0.18 * interpolate(d, [3, 11], [0, 1], {extrapolateRight: 'clamp', easing: Easing.out(Easing.back(4))}) : 1;
	return (
		<>
			{c !== undefined && (
				<div
					style={{
						position: 'absolute',
						left: x - 34 * size * p,
						top: y - 34 * size * p,
						width: 68 * size * p,
						height: 68 * size * p,
						borderRadius: '50%',
						border: `${4 * size}px solid ${C.cream}`,
						boxShadow: `0 0 0 ${2 * size}px ${C.ink}`,
						opacity: 1 - p,
					}}
				/>
			)}
			{hand ? (
				<Pointer x={x} y={y} size={size} s={appear * press} />
			) : (
				<svg
					width={30 * size}
					height={44 * size}
					viewBox="0 0 30 44"
					style={{position: 'absolute', left: x - 3 * size, top: y - 2 * size, transform: `scale(${press})`, transformOrigin: '3px 2px'}}
				>
					<path d="M3 2 L3 34 L11 27 L16.5 40 L22 37.5 L16.5 25 L27 25 Z" fill={C.ink} stroke={C.cream} strokeWidth={2.5} strokeLinejoin="round" />
				</svg>
			)}
		</>
	);
};

/** Short caption on a cream chip, sliding up in and fading out. */
export const Caption: React.FC<{f: number; from: number; to: number; text: string; x: number; y: number; size: number}> = ({f, from, to, text, x, y, size}) => {
	if (f < from || f >= to) return null;
	const a = Math.min(interpolate(f, [from, from + 9], [0, 1], {extrapolateRight: 'clamp'}), interpolate(f, [to - 7, to], [1, 0], {extrapolateLeft: 'clamp'}));
	const dy = interpolate(f, [from, from + 12], [24, 0], {extrapolateRight: 'clamp', easing: Easing.out(Easing.cubic)});
	return (
		<div
			style={{
				position: 'absolute',
				left: x,
				top: y,
				transform: `translateY(${dy}px)`,
				opacity: a,
				background: C.cream,
				color: C.ink,
				fontFamily: HEAD,
				fontWeight: 800,
				fontSize: size,
				lineHeight: 1.05,
				letterSpacing: -0.5,
				padding: `${size * 0.28}px ${size * 0.5}px ${size * 0.34}px`,
				borderRadius: size * 0.42,
				boxShadow: `0 ${size * 0.1}px 0 ${C.ink}`,
				whiteSpace: 'nowrap',
			}}
		>
			{text}
		</div>
	);
};
