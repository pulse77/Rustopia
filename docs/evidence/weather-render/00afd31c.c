
/* WARNING: Removing unreachable block (ram,0x00afd4b8) */
/* NightStar::InitComet(int, CL_Vec2<float>, float) */

void __thiscall NightStar::InitComet(float param_1_00,NightStar *this,int param_1,float *param_4)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  float fVar6;
  undefined4 uVar7;
  float fVar8;
  float local_80;
  
  *(undefined4 *)this = 10;
  GetScreenSize();
  GetScreenSize();
  fVar8 = *param_4;
  fVar6 = (float)RandomRangeFloat(-20.0,20.0);
  *(float *)(this + 4) = fVar8 + fVar6;
  fVar8 = param_4[1];
  fVar6 = (float)RandomRangeFloat(-5.0,5.0);
  *(float *)(this + 8) = fVar8 + fVar6;
  fVar6 = (float)RandomRangeFloat(3.0,4.0);
  *(float *)(this + 0x10) = local_80 * 0.0009765625 * fVar6;
  RandomRange(0xdc,0x100);
  iVar1 = 0xff;
  if ((int)(*(float *)(this + 0x10) * 255.0) < 0x100) {
    iVar1 = (int)(*(float *)(this + 0x10) * 255.0);
  }
  uVar7 = RandomRangeFloat(param_1_00 + -90.0 + 20.0,param_1_00 + 90.0 + -20.0);
  *(undefined4 *)(this + 0xc) = uVar7;
  iVar2 = RandomRange(0,0x80);
  if (param_1 == 0x10) {
    iVar3 = RandomRange(200,0xff);
    iVar5 = 0x80;
    iVar4 = 0;
  }
  else {
    iVar3 = RandomRange(0x80,0xff);
    iVar4 = 200;
    iVar5 = 0xff;
  }
  iVar4 = RandomRange(iVar4,iVar5);
  *(int *)(this + 0x18) = iVar1 + iVar2 * 0x100 + iVar3 * 0x10000 + iVar4 * 0x1000000;
  return;
}

