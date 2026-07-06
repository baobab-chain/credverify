import { Body, Controller, Get, Param, ParseIntPipe, Post } from '@nestjs/common';
import { CredentialsService } from './credentials.service';
import { IssueCredentialDto, RevokeCredentialDto } from './dto/credentials.dto';

@Controller('credentials')
export class CredentialsController {
  constructor(private readonly credentialsService: CredentialsService) {}

  @Post()
  issue(@Body() dto: IssueCredentialDto) {
    return this.credentialsService.issueCredential(
      dto.issuerAddress,
      dto.holderAddress,
      dto.credentialType,
      dto.title,
      dto.institution,
    );
  }

  @Get(':id/verify')
  verify(@Param('id', ParseIntPipe) id: number) {
    return this.credentialsService.verifyCredential(id);
  }

  @Post(':id/revoke')
  revoke(@Param('id', ParseIntPipe) id: number, @Body() dto: RevokeCredentialDto) {
    return this.credentialsService.revokeCredential(id, dto.issuerAddress);
  }
}
