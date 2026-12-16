import React from 'react';
import {AbsoluteFill, Easing, Img, interpolate, staticFile, useCurrentFrame} from 'remotion';
import {BODY, C, Caption, Cursor, CursorKind, Desktop, HEAD, Meta, Shot, frameOf, keys, path, seq, togglePos} from './common';
import filmMeta from '../public/frames/film/meta.json';

const M = filmMeta as Meta;
const W = 1920;
const H = 1080;
const BAR = 44;
/** Island canvas top; the pill hangs from it. */
const Y0 = 96;
/** The script below counts 30 fps beats; the film renders at 60 fps (two frames a beat, frames/film/ at 60 fps). */
export const FPS = 60;
const PER_BEAT = FPS / 30;
/** Beat where the island take (frames/film/0000.png) starts, and where the end card takes over (held 4 s). */
const START = 90;
const END = START + 1320;
export const FILM_FRAMES = (END + 120) * PER_BEAT;
const DROP_L = 150;
const DROP_R = 1770;
const SONGS = ['Never Lost', 'Great Is', 'Washed'];
const ARTISTS = ['Elevation Worship', 'Elevation Worship', 'Elevation Rhythm'];

// Take frames (i) of the scripted events in export_video_frames.
const PLAY = 72;
/** Pause, then play again, on the hover bubble. */
const PAUSE = 218;
const RESUME = 244;
const GRAB = 296;
const EXPAND = 526;
const NEXT = 612;
const PREV = 802;
/** Seek: press the bar's thumb, drag (to 865), let go. */
const SEEK_DOWN = 840;
const SEEK_UP = 868;
const RESIZE_DOWN = [981, 1006];
const RESIZE_UP = [1061, 1086];
/** Click on the system's light/dark switch; the island follows (rig.light flips at 1170). */
const THEME = 1166;
/** The card again, now dark; it closes at 1300. */
const EXPAND_DARK = 1220;

const f0 = (i: number) => frameOf(M, i * PER_BEAT);
const w = (i: number) => f0(i).pill[2];
/** Screen x of the pill's fixed point (its anchor): centre, left edge or right edge, by its screen third. */
const anchorX = (i: number) => {
	if (i < GRAB) return 960;
	if (i < 331) return keys(i, [[GRAB, 960], [331, DROP_L + 0.5 * w(331)]]);
	if (i < 361) return DROP_L;
	if (i < 406) return keys(i, [[361, DROP_L], [406, DROP_R - w(406)]]);
	if (i < 436) return DROP_R;
	if (i < 476) return keys(i, [[436, DROP_R], [476, 960 + 0.5 * w(476)]]);
	return 960;
};
const canvasX = (i: number) => anchorX(i) - f0(i).anchor;
const pillPoint = (i: number): [number, number] => {
	const p = f0(i).pill;
	return [canvasX(i) + p[0] + p[2] / 2, Y0 + p[1] + p[3] * 0.55];
};
const button = (i: number, k: number): [number, number] => {
	const b = f0(i).buttons[k];
	return [canvasX(i) + b[0], Y0 + b[1]];
};
const edge = (i: number): [number, number] => {
	const p = f0(i).pill;
	return [canvasX(i) + p[0] + p[2] / 2, Y0 + p[1] + p[3] - 3];
};
const bubble = (i: number, k: number): [number, number] => {
	const b = f0(i).bubbles[k];
	return [canvasX(i) + b[0], Y0 + b[1]];
};
/** Point on the card's progress bar at `frac` of the song. */
const trackAt = (i: number, frac: number): [number, number] => {
	const [x0, x1, y] = f0(i).track;
	const c = f0(i).card;
	return [canvasX(i) + c[0] + x0 + (x1 - x0) * frac, Y0 + c[1] + y];
};
/** The seek's start and end on the bar, read off the take: song position over length. */
const frac = (i: number) => f0(i).pos / f0(i).len;

const PLAYER = {x: 510, y: 330, w: 900, h: 420};
/** Centre of the window's play button (text column centre, transport row), measured on a render. */
const playBtn: [number, number] = [1120, 665];

const cursorAt = (i: number): [number, number] => {
	const rest: [number, number] = [1500, 880];
	if (i < 120) return path(i, [[0, ...rest], [20, ...rest], [62, ...playBtn], [110, ...playBtn], [119, 1480, 860]]);
	if (i < GRAB)
		return path(i, [
			[120, 1480, 860],
			[160, ...rest],
			[175, ...rest],
			[195, ...pillPoint(195)],
			[204, ...pillPoint(195)],
			[214, ...bubble(214, 1)],
			[RESUME + 8, ...bubble(214, 1)],
			[266, ...pillPoint(195)],
			[GRAB, ...pillPoint(195)],
		]);
	// While dragging, the cursor carries the pill: it moves with the anchor; the anchor re-bases on each drop.
	const c0 = pillPoint(195);
	const c1: [number, number] = [c0[0] + DROP_L + 0.5 * w(331) - 960, c0[1]];
	const c2: [number, number] = [c1[0] + DROP_R - w(406) - DROP_L, c0[1]];
	const c3: [number, number] = [c2[0] + 960 + 0.5 * w(476) - DROP_R, c0[1]];
	if (i < 331) return [c0[0] + anchorX(i) - 960, c0[1]];
	if (i < 361) return c1;
	if (i < 406) return [c1[0] + anchorX(i) - DROP_L, c0[1]];
	if (i < 436) return c2;
	if (i < 476) return [c2[0] + anchorX(i) - DROP_R, c0[1]];
	if (i < 546) return path(i, [[476, ...c3], [496, ...c3], [514, ...pillPoint(514)], [EXPAND, ...pillPoint(514)]]);
	if (i < SEEK_DOWN)
		return path(i, [
			[546, ...pillPoint(514)],
			[596, ...button(586, 2)],
			[726, ...button(726, 2)],
			[776, ...button(776, 0)],
			[826, ...button(826, 0)],
			[SEEK_DOWN - 4, ...trackAt(SEEK_DOWN, frac(SEEK_DOWN))],
		]);
	// The thumb follows the drag; it stays under the cursor until the button is let go.
	if (i < SEEK_UP) return trackAt(SEEK_DOWN, frac(SEEK_DOWN) + (frac(SEEK_UP) - frac(SEEK_DOWN)) * Math.min(1, ((i - SEEK_DOWN) / 25) ** 2 * (3 - 2 * Math.min(1, (i - SEEK_DOWN) / 25))));
	const e = edge(956);
	const row = f0(1046).pill[3] - f0(971).pill[3];
	const toggle: [number, number] = [togglePos(W, BAR)[0] + 4, togglePos(W, BAR)[1] + 4];
	return path(i, [
		[SEEK_UP, ...trackAt(SEEK_DOWN, frac(SEEK_UP))],
		[876, ...trackAt(SEEK_DOWN, frac(SEEK_UP))],
		[900, ...rest],
		[936, ...rest],
		[971, ...e],
		[RESIZE_DOWN[0], ...e],
		[RESIZE_DOWN[1], e[0], e[1] + row],
		[RESIZE_UP[0], e[0], e[1] + row],
		[RESIZE_UP[1], ...e],
		[1101, ...e],
		[1126, ...rest],
		[THEME - 6, ...toggle],
		[1192, ...toggle],
		[1214, ...pillPoint(1214)],
		[1240, ...pillPoint(1214)],
		[1290, ...rest],
	]);
};
const cursorKind = (i: number): CursorKind => {
	if (i >= 276 && i < 496) return i >= GRAB && i < 476 && !(i >= 331 && i < 361) && !(i >= 406 && i < 436) ? 'grabbing' : 'grab';
	if (i >= 961 && i < 1106) return 'resize';
	// Holding the bar's thumb for the whole seek drag.
	if (i >= SEEK_DOWN && i < SEEK_UP + 4) return 'pointer';
	return 'arrow';
};

const CAPTIONS: [number, number, string][] = [
	[4, 78, 'Play a song in your music app'],
	[82, 192, 'The lyrics show up, word by word'],
	[195, 288, 'Point at it to play, pause or skip'],
	[288, 501, 'Drag it anywhere: left, center or right'],
	[506, 606, 'Click it to open the card'],
	[606, 834, 'Skip songs right from the card'],
	[836, 920, 'Drag the bar to jump around the song'],
	[946, 1131, 'Pull the edge for one or two lines'],
	[1136, 1318, 'Light, dark, or follows your system'],
];

const fmt = (ms: number) => `${Math.floor(ms / 60000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, '0')}`;

/** A plain music app window (no brand), showing what the island follows. */
const Player: React.FC<{i: number}> = ({i}) => {
	const fr = f0(i);
	const k = Math.max(0, SONGS.indexOf(fr.title));
	const playing = i >= PLAY;
	const open = interpolate(i, [0, 14], [0, 1], {extrapolateRight: 'clamp', easing: Easing.out(Easing.back(1.4))});
	// Gone fast once the island has the lyrics: a quick wind-up, then it drops away.
	const away = interpolate(i, [112, 124], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing: Easing.in(Easing.back(2.2))});
	if (away >= 1) return null;
	const press = i >= PLAY && i < PLAY + 5 ? 0.9 : 1;
	return (
		<div
			style={{
				position: 'absolute',
				left: PLAYER.x,
				top: PLAYER.y,
				width: PLAYER.w,
				height: PLAYER.h,
				background: '#FFFFFF',
				borderRadius: 28,
				boxShadow: '0 30px 80px -30px rgba(16,23,46,.55), 0 0 0 1px rgba(16,23,46,.08)',
				opacity: open * Math.min(1, 1.4 - 1.4 * away),
				transform: `translateY(${away * 700}px) scale(${(0.9 + 0.1 * open) * (1 - 0.45 * away)}) rotate(${away * -6}deg)`,
				fontFamily: BODY,
				color: C.ink,
				overflow: 'hidden',
			}}
		>
			<div style={{height: 56, display: 'flex', alignItems: 'center', gap: 10, padding: '0 22px', background: '#F2EEE6'}}>
				{['#FF6159', '#FFBD2E', '#28C941'].map((c) => (
					<div key={c} style={{width: 16, height: 16, borderRadius: 8, background: c}} />
				))}
				<div style={{marginLeft: 16, fontWeight: 700, fontSize: 24, opacity: 0.7}}>Music</div>
			</div>
			<div style={{display: 'flex', gap: 36, padding: 36}}>
				<Img src={staticFile(`frames/art/${k}.png`)} style={{width: 290, height: 290, borderRadius: 20}} />
				<div style={{flex: 1, paddingTop: 20}}>
					<div style={{fontWeight: 800, fontSize: 48, lineHeight: 1.1}}>{SONGS[k]}</div>
					<div style={{fontSize: 30, opacity: 0.65, marginTop: 6}}>{ARTISTS[k]}</div>
					<div style={{marginTop: 40, height: 8, borderRadius: 4, background: 'rgba(16,23,46,.12)'}}>
						<div style={{width: `${(100 * fr.pos) / fr.len}%`, height: 8, borderRadius: 4, background: C.ink}} />
					</div>
					<div style={{display: 'flex', justifyContent: 'space-between', fontSize: 22, opacity: 0.6, marginTop: 8}}>
						<span>{fmt(fr.pos)}</span>
						<span>{fmt(fr.len)}</span>
					</div>
					<div style={{display: 'flex', justifyContent: 'center', alignItems: 'center', gap: 44, marginTop: 4}}>
						<svg width={44} height={44} viewBox="-12 -12 24 24"><path d="M5 -6 L5 6 L-5 0 Z M-5 -6 H-7 V6 H-5 Z" fill={C.ink} /></svg>
						<div style={{width: 76, height: 76, borderRadius: 38, background: C.ink, display: 'grid', placeItems: 'center', transform: `scale(${press})`}}>
							<svg width={40} height={40} viewBox="-12 -12 24 24">
								<path d={playing ? 'M-6 -7 H-2 V7 H-6 Z M2 -7 H6 V7 H2 Z' : 'M-5 -7 L-5 7 L7 0 Z'} fill={C.cream} />
							</svg>
						</div>
						<svg width={44} height={44} viewBox="-12 -12 24 24"><path d="M-5 -6 L-5 6 L5 0 Z M5 -6 H7 V6 H5 Z" fill={C.ink} /></svg>
					</div>
				</div>
			</div>
		</div>
	);
};

/** Title word that fills with sky from left to right as it is "sung". */
const SungWord: React.FC<{text: string; p: number}> = ({text, p}) => (
	<span style={{position: 'relative', display: 'inline-block'}}>
		<span style={{color: C.ink, opacity: 0.18}}>{text}</span>
		<span style={{position: 'absolute', left: 0, top: 0, color: C.sky, clipPath: `inset(0 ${100 - p * 100}% 0 0)`}}>{text}</span>
	</span>
);

const TitleCard: React.FC<{f: number}> = ({f}) => {
	const lift = keys(f, [[70, 0], [92, -H]]);
	const p1 = interpolate(f, [8, 18], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'});
	const p2 = interpolate(f, [18, 28], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'});
	const pop = interpolate(f, [0, 12], [0.85, 1], {extrapolateRight: 'clamp', easing: Easing.out(Easing.back(2))});
	return (
		<AbsoluteFill style={{background: C.cream, transform: `translateY(${lift}px)`, alignItems: 'center', justifyContent: 'center', flexDirection: 'column'}}>
			<Img src={staticFile('icon.png')} style={{width: 200, height: 200, transform: `scale(${pop})`}} />
			<div style={{fontFamily: HEAD, fontWeight: 800, fontSize: 190, letterSpacing: -4, lineHeight: 1.05, marginTop: 20}}>
				<SungWord text="Lyrics" p={p1} /> <SungWord text="Island" p={p2} />
			</div>
		</AbsoluteFill>
	);
};

const EndCard: React.FC<{f: number}> = ({f}) => {
	const rise = keys(f, [[0, H], [18, 0]]);
	const a = (k: number) => interpolate(f, [12 + k * 5, 24 + k * 5], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'});
	const dy = (k: number) => (1 - a(k)) * 30;
	return (
		<AbsoluteFill style={{background: C.cream, transform: `translateY(${rise}px)`, alignItems: 'center', justifyContent: 'center', flexDirection: 'column', color: C.ink}}>
			<Img src={staticFile('icon.png')} style={{width: 180, height: 180, opacity: a(0), transform: `translateY(${dy(0)}px)`}} />
			<div style={{fontFamily: HEAD, fontWeight: 800, fontSize: 150, letterSpacing: -3, lineHeight: 1.05, marginTop: 18, opacity: a(1), transform: `translateY(${dy(1)}px)`}}>Lyrics Island</div>
			<div style={{fontFamily: BODY, fontWeight: 600, fontSize: 46, marginTop: 18, opacity: a(2), transform: `translateY(${dy(2)}px)`}}>Free for Linux, Windows and macOS</div>
			<div
				style={{
					fontFamily: BODY,
					fontWeight: 700,
					fontSize: 38,
					marginTop: 26,
					color: C.sky,
					borderBottom: `5px solid ${C.sunset}`,
					paddingBottom: 4,
					opacity: a(3),
					transform: `translateY(${dy(3)}px)`,
				}}
			>
				lyrics.yoelngl.com
			</div>
		</AbsoluteFill>
	);
};

export const Film: React.FC = () => {
	const f = useCurrentFrame() / PER_BEAT;
	const take = Math.max(0, Math.min(Math.round((f - START) * PER_BEAT), M.frames.length - 1));
	const i = take / PER_BEAT;
	const [cx, cy] = cursorAt(i);
	const night = interpolate(i, [THEME, THEME + 8], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'});
	// The island window fades in over the app's 220 ms once a song plays.
	const shown = interpolate(i, [PLAY + 3, PLAY + 10], [0, 1], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp', easing: Easing.out(Easing.quad)});
	return (
		<AbsoluteFill style={{background: C.cream, overflow: 'hidden'}}>
			{f < END + 20 && (
				<>
					<Desktop w={W} h={H} night={night} bar={BAR} />
					<Player i={i} />
					<Shot src={seq('film', take)} x={canvasX(i)} y={Y0} w={M.w} h={M.h} style={{opacity: shown}} />
					{CAPTIONS.map(([from, to, text]) => (
						<Caption key={text} f={i} from={from} to={to} text={text} x={80} y={H - 170} size={60} />
					))}
					{f >= START && (
						<Cursor f={i} x={cx} y={cy} clicks={[PLAY, PAUSE, RESUME, EXPAND, NEXT, PREV, SEEK_DOWN, THEME, EXPAND_DARK]} size={1.4} kind={cursorKind(i)} />
					)}
				</>
			)}
			{f < START + 4 && <TitleCard f={f} />}
			{f >= END && <EndCard f={f - END} />}
		</AbsoluteFill>
	);
};
