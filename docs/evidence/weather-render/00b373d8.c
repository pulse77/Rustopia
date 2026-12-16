
/* WolfHead::Init() */

void __thiscall WolfHead::Init(WolfHead *this)

{
  undefined4 uVar1;
  
  this[0x15] = (WolfHead)0x0;
  uVar1 = RandomRangeFloat(0.0,5.0);
  *(undefined4 *)(this + 0x10) = uVar1;
  uVar1 = RandomRangeFloat(0.0,1024.0);
  *(undefined4 *)this = uVar1;
  uVar1 = RandomRangeFloat(256.0,1024.0);
  *(undefined4 *)(this + 4) = uVar1;
  uVar1 = RandomRangeFloat(0.5,1.0);
  *(undefined4 *)(this + 8) = 0;
  *(undefined4 *)(this + 0xc) = uVar1;
  this[0x14] = (WolfHead)(*(float *)this < 512.0);
                    /* try { // try from 00b37468 to 00c37523 has its CatchHandler @ 00b372ac */
  return;
}

