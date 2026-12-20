Feature: Presigned URLs

  Scenario: A presigned URL expires
    Given I upload "report.pdf" with:
      """
      report
      """
    When I presign a "GET" url for "report.pdf" valid for "2" seconds as "url"
    And I request "<<url>>" using HTTP GET
    And I expect the next assertion to pass within "10" seconds, checking every "500" milliseconds
    Then the response code is 403
