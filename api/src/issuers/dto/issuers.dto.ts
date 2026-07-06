import { IsString } from 'class-validator';

export class RegisterIssuerDto {
  @IsString()
  issuerAddress: string;

  @IsString()
  name: string;
}
