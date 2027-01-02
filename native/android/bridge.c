#include <jni.h>
#include <android/asset_manager_jni.h>
#include "../core/murmur.h"

JNIEXPORT jboolean JNICALL Java_local_murmur_voice_VoiceKeyboard_begin(
 JNIEnv *env,jclass cls,jobject manager,jboolean bn){
 int result=murmur_begin(NULL,0,NULL,0,bn);
 if(result!=1)return result==0;
 AAssetManager *assets=AAssetManager_fromJava(env,manager);
 if(!assets)return JNI_FALSE;
 AAsset *model=AAssetManager_open(assets,bn?"bn.tzf":"en-ru-uk.tzf",AASSET_MODE_BUFFER);
 AAsset *vad=AAssetManager_open(assets,"silero_vad.onnx",AASSET_MODE_BUFFER);
 if(model && vad)result=murmur_begin(AAsset_getBuffer(model),AAsset_getLength(model),
     AAsset_getBuffer(vad),AAsset_getLength(vad),bn);
 if(model)AAsset_close(model);
 if(vad)AAsset_close(vad);
 return result==0;
}
JNIEXPORT void JNICALL Java_local_murmur_voice_VoiceKeyboard_resetStream(JNIEnv *env,jclass cls){
 murmur_cancel();
}
JNIEXPORT jbyteArray JNICALL Java_local_murmur_voice_VoiceKeyboard_feed(
 JNIEnv *env,jclass cls,jshortArray pcm,jboolean end){
 if(!pcm)return NULL;
 jsize n=(*env)->GetArrayLength(env,pcm);
 if(n>3200)return NULL;
 jshort samples[3200];
 if(n)(*env)->GetShortArrayRegion(env,pcm,0,n,samples);
 if((*env)->ExceptionCheck(env))return NULL;
 uint8_t out[65536];
 int size=murmur_feed(samples,n,2 | end,out,sizeof out);
 if(size<0)return NULL;
 jbyteArray result=(*env)->NewByteArray(env,size);
 if(result && size)(*env)->SetByteArrayRegion(env,result,0,size,(const jbyte*)out);
 return result;
}

extern size_t murmur_avro(const unsigned char *, size_t, unsigned char *, size_t);
JNIEXPORT jstring JNICALL Java_local_murmur_voice_VoiceKeyboard_avro(
    JNIEnv *env, jclass cls, jstring raw) {
    jsize len = (*env)->GetStringUTFLength(env, raw);
    if (len > 128) return NULL;
    const char *input = (*env)->GetStringUTFChars(env, raw, NULL);
    if (!input) return NULL;
    // Bengali and ASCII are BMP characters with identical UTF-8 and JNI encoding.
    unsigned char output[2049];
    size_t n = murmur_avro((const unsigned char *)input, len, output, sizeof output - 1);
    (*env)->ReleaseStringUTFChars(env, raw, input);
    output[n] = 0;
    return (*env)->NewStringUTF(env, (const char *)output);
}
