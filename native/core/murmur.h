#pragma once
#include <stdint.h>
#include <stddef.h>
int32_t murmur_decode(const uint8_t *model, size_t modelBytes, const uint8_t *vad, size_t vadBytes,
                      const int16_t *pcm, size_t sampleCount, int32_t bengali, uint8_t *output, size_t capacity);
#ifdef __linux__
/* With zero samples, warm the language cache without decoding. */
int32_t murmur_local(const char *modelsDir, int32_t bengali, const int16_t *pcm,
                     size_t sampleCount, uint8_t *output, size_t capacity);
#endif
/* Same worker thread for the entire session. Feed returns a replaceable UTF-8
 * preview with flags 0/1. Use flags 2/3 for append-only deltas. Low bit ends the session. Cancel if the editor changes. */
int32_t murmur_begin(const uint8_t *,size_t,const uint8_t *,size_t,int32_t);
int32_t murmur_feed(const int16_t *,size_t,int32_t,uint8_t *,size_t);
void murmur_cancel(void);
