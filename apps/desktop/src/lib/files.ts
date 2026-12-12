import type { AssetEntry } from "../types/generated/AssetEntry";
import type { AssetRef } from "../types/generated/AssetRef";

export const IMAGE_EXT = ["png", "jpg", "jpeg", "webp", "tiff"];
export const AUDIO_EXT = ["wav", "mp3", "m4a", "aac", "flac", "ogg", "aif", "aiff"];

/** The file name of a path, if there is one. */
export const baseName = (p?: string) => (p ? p.split("/").pop() : undefined);

export const absRef = (path: string): AssetRef => ({ scope: "absolute", path });
export const refOf = (a: AssetEntry): AssetRef => ({ scope: a.scope, path: a.path, contentHash: a.hash });
